//! 照片自己的拍摄时间（R4 #77）：只读图片文件里**嵌的**日期。
//!
//! 规则（2027-01-03 管理者裁定）：一张照片的年份**只来自它自己嵌的拍摄时间**，或者干脆没有
//! 年份——**不拿文件 mtime、不拿扫描年份、不从文件名或标题里猜**（`Blade Runner 2049` 不是
//! 2049 年的照片）。
//!
//! 读的是 JPEG 的 `APP1`/`Exif` 或 TIFF 头的 IFD0 → ExifIFD，**只认 `0x9003` `DateTimeOriginal`**
//! （拍摄时间）：
//! - 没有它就没有年份。`0x9004` `DateTimeDigitized` **不看**（那张 1990 年的老照片是哪年
//!   扫进电脑的，拿它上屏就是又一个错年份）；IFD0 的 `0x0132` `DateTime` **也不看**：
//!   那是文件被改的时间，不是拍摄时间。
//!
//! EXIF 的日期没有时区（除非带 `0x9011` `OffsetTimeOriginal`，读到就按它换算成 UTC，读不到
//! 就当 UTC 用；上屏只用年/月/日）。PNG / WebP / HEIC 里嵌的日期不读——读不到就是没有年份，
//! 绝不拿别的日期顶上。

use chrono::{DateTime, Datelike, FixedOffset, NaiveDateTime, TimeZone, Utc};

/// ExifIFD 的偏移（IFD0 里的一个 LONG）。
const TAG_EXIF_IFD: u16 = 0x8769;
/// 拍摄时间（唯一认的日期字段，R4 #77）。
const TAG_DATE_TIME_ORIGINAL: u16 = 0x9003;
/// `DateTimeOriginal` 的时区偏移（`+02:00`）。
const TAG_OFFSET_TIME_ORIGINAL: u16 = 0x9011;

/// 一张照片嵌的拍摄时间（UTC）。没有 EXIF、没有日期、或不是能读的图片格式就是 `None`。
pub fn capture_date(bytes: &[u8]) -> Option<DateTime<Utc>> {
    let tiff = tiff_section(bytes)?;
    let little = match tiff.get(0..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let tiff = Tiff { data: tiff, little };
    // TIFF 头：magic 42 加上 IFD0 的偏移。
    if tiff.u16(2)? != 42 {
        return None;
    }
    let ifd0 = tiff.entries(tiff.u32(4)? as usize)?;
    let mut ifds: Vec<Vec<Entry>> = Vec::new();
    if let Some(offset) = ifd0
        .iter()
        .find(|entry| entry.tag == TAG_EXIF_IFD)
        .map(|entry| entry.value)
    {
        if let Some(entries) = tiff.entries(offset as usize) {
            ifds.push(entries);
        }
    }
    ifds.push(ifd0);

    let offset = offset_minutes(&ifds, &tiff);
    // 只读 `DateTimeOriginal`；两个 IFD 都看一眼（有些写入器把 0x9003 放进 IFD0）。
    for entries in &ifds {
        let Some(entry) = entries
            .iter()
            .find(|entry| entry.tag == TAG_DATE_TIME_ORIGINAL)
        else {
            continue;
        };
        let Some(text) = tiff.ascii(entry) else {
            continue;
        };
        let Some(taken) = parse_exif_datetime(&text) else {
            continue;
        };
        return Some(to_utc(taken, offset));
    }
    None
}

/// JPEG 的 `APP1`（`Exif\0\0` 之后那一段）或者整个 TIFF 文件——都是同一个 TIFF 结构。
fn tiff_section(bytes: &[u8]) -> Option<&[u8]> {
    if bytes.starts_with(&[0xFF, 0xD8]) {
        // 逐段走到 APP1；扫到 SOS（0xDA）就说明这个文件里没有 EXIF 段。
        let mut cursor = 2usize;
        while cursor + 4 <= bytes.len() {
            if bytes[cursor] != 0xFF {
                return None;
            }
            let marker = bytes[cursor + 1];
            if marker == 0xDA || marker == 0xD9 {
                return None;
            }
            // 没有长度字段的标记：TEM、SOI、RSTn。
            if marker == 0x01 || marker == 0xD8 || (0xD0..=0xD7).contains(&marker) {
                cursor += 2;
                continue;
            }
            let length = u16::from_be_bytes([bytes[cursor + 2], bytes[cursor + 3]]) as usize;
            if length < 2 || cursor + 2 + length > bytes.len() {
                return None;
            }
            let body = &bytes[cursor + 4..cursor + 2 + length];
            if marker == 0xE1 {
                if let Some(rest) = body.strip_prefix(b"Exif\0\0") {
                    return Some(rest);
                }
            }
            cursor += 2 + length;
        }
        return None;
    }
    if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        return Some(bytes);
    }
    None
}

struct Tiff<'a> {
    data: &'a [u8],
    little: bool,
}

/// IFD 的一个条目（12 字节）：tag、type、count、值或值的偏移。
struct Entry {
    tag: u16,
    count: u32,
    value: u32,
}

impl<'a> Tiff<'a> {
    fn u16(&self, offset: usize) -> Option<u16> {
        let bytes = self.data.get(offset..offset + 2)?;
        Some(if self.little {
            u16::from_le_bytes([bytes[0], bytes[1]])
        } else {
            u16::from_be_bytes([bytes[0], bytes[1]])
        })
    }

    fn u32(&self, offset: usize) -> Option<u32> {
        let bytes = self.data.get(offset..offset + 4)?;
        Some(if self.little {
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        } else {
            u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        })
    }

    /// 一个 IFD 的全部条目。
    fn entries(&self, offset: usize) -> Option<Vec<Entry>> {
        let count = self.u16(offset)? as usize;
        // 坏文件可能写一个天文数字：按文件长度兜住。
        if count > self.data.len() / 12 {
            return None;
        }
        let mut entries = Vec::with_capacity(count);
        for index in 0..count {
            let at = offset + 2 + index * 12;
            entries.push(Entry {
                tag: self.u16(at)?,
                count: self.u32(at + 4)?,
                value: self.u32(at + 8)?,
            });
        }
        Some(entries)
    }

    /// ASCII 值（日期是 19/20 个字节，所以永远走偏移分支；4 字节以内不当日期用）。
    fn ascii(&self, entry: &Entry) -> Option<String> {
        let length = entry.count as usize;
        if !(5..=64).contains(&length) {
            return None;
        }
        let at = entry.value as usize;
        let bytes = self.data.get(at..at + length)?;
        let text = String::from_utf8_lossy(bytes);
        Some(text.trim_end_matches('\0').trim().to_owned())
    }
}

/// `OffsetTimeOriginal`（`0x9011`）：`+02:00` 之类，换成分钟。读不到就当时区未知。
fn offset_minutes(ifds: &[Vec<Entry>], tiff: &Tiff<'_>) -> Option<i32> {
    for entries in ifds {
        let Some(entry) = entries
            .iter()
            .find(|entry| entry.tag == TAG_OFFSET_TIME_ORIGINAL)
        else {
            continue;
        };
        let text = tiff.ascii(entry)?;
        let sign = match text.chars().next()? {
            '+' => 1,
            '-' => -1,
            _ => return None,
        };
        let (hours, minutes) = text[1..].split_once(':')?;
        let hours: i32 = hours.trim().parse().ok()?;
        let minutes: i32 = minutes.trim().parse().ok()?;
        return Some(sign * (hours * 60 + minutes));
    }
    None
}

/// `YYYY:MM:DD HH:MM:SS`（EXIF 自己的格式）。`0000:00:00 00:00:00` 这类空值解析不出来。
fn parse_exif_datetime(text: &str) -> Option<NaiveDateTime> {
    let taken = NaiveDateTime::parse_from_str(text, "%Y:%m:%d %H:%M:%S").ok()?;
    // 1826 年是第一张照片的年份：更早的只可能是没写好的字段。
    if !(1826..=9999).contains(&taken.year()) {
        return None;
    }
    Some(taken)
}

fn to_utc(taken: NaiveDateTime, offset_minutes: Option<i32>) -> DateTime<Utc> {
    match offset_minutes.and_then(|minutes| FixedOffset::east_opt(minutes * 60)) {
        Some(offset) => offset
            .from_local_datetime(&taken)
            .single()
            .map(|local| local.with_timezone(&Utc))
            .unwrap_or_else(|| taken.and_utc()),
        None => taken.and_utc(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 一张最小的 JPEG + EXIF：`SOI`、`APP1`(Exif)、`EOI`。
    /// TIFF：8 字节头 → IFD0（一个 ExifIFD 指针）→ ExifIFD（`0x9003`，可选 `0x9011`）→ 值区。
    fn jpeg_with_exif(date: &str, offset: Option<&str>) -> Vec<u8> {
        jpeg_with_date(TAG_DATE_TIME_ORIGINAL, date, offset)
    }

    /// 同上，但可以指定写哪个日期字段（测“只认 0x9003”）。
    fn jpeg_with_date(tag: u16, date: &str, offset: Option<&str>) -> Vec<u8> {
        let date_field = format!("{date}\0");
        let offset_field = offset.map(|offset| format!("{offset}\0"));
        let exif_count: u16 = if offset_field.is_some() { 2 } else { 1 };
        let ifd0_at = 8usize;
        let exif_ifd_at = ifd0_at + 2 + 12 + 4;
        let values_at = exif_ifd_at + 2 + exif_count as usize * 12 + 4;

        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II");
        tiff.extend_from_slice(&42u16.to_le_bytes());
        tiff.extend_from_slice(&(ifd0_at as u32).to_le_bytes());
        // IFD0：一个条目，ExifIFD 的偏移。
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&TAG_EXIF_IFD.to_le_bytes());
        tiff.extend_from_slice(&4u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&(exif_ifd_at as u32).to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());
        // ExifIFD。
        tiff.extend_from_slice(&exif_count.to_le_bytes());
        tiff.extend_from_slice(&tag.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&(date_field.len() as u32).to_le_bytes());
        tiff.extend_from_slice(&(values_at as u32).to_le_bytes());
        if let Some(offset_field) = &offset_field {
            tiff.extend_from_slice(&TAG_OFFSET_TIME_ORIGINAL.to_le_bytes());
            tiff.extend_from_slice(&2u16.to_le_bytes());
            tiff.extend_from_slice(&(offset_field.len() as u32).to_le_bytes());
            tiff.extend_from_slice(&((values_at + date_field.len()) as u32).to_le_bytes());
        }
        tiff.extend_from_slice(&0u32.to_le_bytes());
        // 值区。
        tiff.extend_from_slice(date_field.as_bytes());
        if let Some(offset_field) = &offset_field {
            tiff.extend_from_slice(offset_field.as_bytes());
        }

        let mut app1 = b"Exif\0\0".to_vec();
        app1.extend_from_slice(&tiff);
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1];
        jpeg.extend_from_slice(&((app1.len() + 2) as u16).to_be_bytes());
        jpeg.extend_from_slice(&app1);
        jpeg.extend_from_slice(&[0xFF, 0xD9]);
        jpeg
    }

    #[test]
    fn a_jpeg_with_exif_answers_its_capture_time() {
        let bytes = jpeg_with_exif("1990:08:12 14:03:22", None);
        let taken = capture_date(&bytes).expect("DateTimeOriginal");
        assert_eq!(
            taken.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            "1990-08-12T14:03:22Z"
        );
        assert_eq!(taken.year(), 1990);
    }

    #[test]
    fn an_offset_in_exif_is_applied_and_a_missing_one_is_utc() {
        let saved = jpeg_with_exif("1990:08:12 23:30:00", Some("+02:00"));
        let taken = capture_date(&saved).expect("DateTimeOriginal with an offset");
        assert_eq!(
            taken.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            "1990-08-12T21:30:00Z"
        );
        // 没有偏移就是 UTC，不猜本地时区。
        let plain = jpeg_with_exif("1990:08:12 23:30:00", None);
        assert_eq!(
            capture_date(&plain).unwrap().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            "1990-08-12T23:30:00Z"
        );
    }

    /// 大端 TIFF（`MM`）也能读，而且 `0x9003` 直接落在 IFD0 里也认。
    #[test]
    fn a_big_endian_tiff_file_is_read_too() {
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"MM");
        tiff.extend_from_slice(&42u16.to_be_bytes());
        tiff.extend_from_slice(&8u32.to_be_bytes());
        tiff.extend_from_slice(&1u16.to_be_bytes());
        tiff.extend_from_slice(&TAG_DATE_TIME_ORIGINAL.to_be_bytes());
        tiff.extend_from_slice(&2u16.to_be_bytes());
        tiff.extend_from_slice(&20u32.to_be_bytes());
        tiff.extend_from_slice(&26u32.to_be_bytes());
        tiff.extend_from_slice(&0u32.to_be_bytes());
        tiff.extend_from_slice(b"1990:08:12 14:03:22\0");
        let taken = capture_date(&tiff).expect("a TIFF's own EXIF");
        assert_eq!(taken.year(), 1990);
    }

    #[test]
    fn a_plain_image_has_no_capture_time() {
        // 没有 APP1 的 JPEG：mtime 不是拍摄时间，所以这里什么都没有。
        assert!(capture_date(&[0xFF, 0xD8, 0xFF, 0xDB, 0x00, 0x10]).is_none());
        // 不是图片的字节、空文件。
        assert!(capture_date(b"not an image at all").is_none());
        assert!(capture_date(&[]).is_none());
        // EXIF 段被截掉的 JPEG。
        let cut = jpeg_with_exif("1990:08:12 14:03:22", None);
        assert!(capture_date(&cut[..12]).is_none());
    }

    #[test]
    fn an_unwritten_exif_date_is_not_a_date() {
        // 有些相机写 `0000:00:00 00:00:00`：解析不出来，就是没有。
        assert!(parse_exif_datetime("0000:00:00 00:00:00").is_none());
        assert!(parse_exif_datetime("").is_none());
        assert!(parse_exif_datetime("    :  :     :  :  ").is_none());
        // 太早的年份也只可能是坏字段。
        assert!(parse_exif_datetime("1800:01:01 00:00:00").is_none());
        // 而一张 EXIF 写着空日期的图，仍然没有拍摄时间。
        let blank = jpeg_with_exif("0000:00:00 00:00:00", None);
        assert!(capture_date(&blank).is_none());
    }

    /// 只认 `DateTimeOriginal`（0x9003）：一张只有 `DateTimeDigitized`（0x9004）或文件修改
    /// 时间（0x0132）的图**没有**拍摄时间——那张 1990 年的老照片是哪年扫进电脑的，不能当作
    /// 它的年份（R4 #77 的裁定）。
    #[test]
    fn only_date_time_original_counts() {
        let digitized = jpeg_with_date(0x9004, "2020:03:04 09:00:00", None);
        assert!(capture_date(&digitized).is_none(), "DateTimeDigitized is not the capture");
        let modified = jpeg_with_date(0x0132, "2020:03:04 09:00:00", None);
        assert!(capture_date(&modified).is_none(), "DateTime is the file change time");
    }
}
