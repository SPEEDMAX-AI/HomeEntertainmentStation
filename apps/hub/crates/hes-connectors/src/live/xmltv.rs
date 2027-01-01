//! XMLTV guide parsing (v0.2). Streaming, like the old launcher: a guide can be tens of
//! megabytes, so the document is walked with quick-xml instead of being DOM-parsed.
//!
//! Timestamps are `YYYYMMDDHHMMSS +HHMM` and are converted by arithmetic, never through a
//! local-time parser - the wall clock in the file is already local to its own offset.

use chrono::{DateTime, TimeZone, Utc};
use hes_connector_api::ConnectorError;
use quick_xml::events::Event;
use quick_xml::Reader;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpgChannel {
    pub id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpgProgramme {
    pub channel_id: String,
    pub title: String,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Epg {
    pub channels: Vec<EpgChannel>,
    pub programmes: Vec<EpgProgramme>,
    /// Programmes dropped by the time window or with unparseable times.
    pub skipped: usize,
}

/// `YYYYMMDDHHMMSS +HHMM` to UTC milliseconds. `None` for anything malformed.
pub fn parse_xmltv_time(value: &str) -> Option<i64> {
    let s = value.trim();
    if s.len() < 12 || !s.as_bytes()[..12].iter().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let num = |from: usize, to: usize| s.get(from..to)?.parse::<i64>().ok();
    let (year, month, day, hour, minute) = (
        num(0, 4)?,
        num(4, 6)?,
        num(6, 8)?,
        num(8, 10)?,
        num(10, 12)?,
    );
    let second = if s.len() >= 14 && s.as_bytes()[12..14].iter().all(|b| b.is_ascii_digit()) {
        num(12, 14)?
    } else {
        0
    };
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let rest = s.get(14..).unwrap_or("").trim();
    let mut offset_minutes = 0i64;
    if !rest.is_empty() {
        let sign = match rest.chars().next()? {
            '+' => 1i64,
            '-' => -1i64,
            _ => return None,
        };
        let digits: String = rest[1..].chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() < 2 {
            return None;
        }
        let offset_hours: i64 = digits[..2].parse().ok()?;
        let offset_mins: i64 = if digits.len() >= 4 {
            digits[2..4].parse().ok()?
        } else {
            0
        };
        if offset_hours > 14 || offset_mins > 59 {
            return None;
        }
        offset_minutes = sign * (offset_hours * 60 + offset_mins);
    }
    let days = days_from_civil(year, month, day);
    let ms = (days * 86_400 + hour * 3_600 + minute * 60 + second.min(59)) * 1000;
    Some(ms - offset_minutes * 60_000)
}

/// Days since 1970-01-01 for a proleptic Gregorian date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn attr_value(event: &quick_xml::events::BytesStart<'_>, key: &str) -> Option<String> {
    for attribute in event.attributes().flatten() {
        if attribute.key.as_ref().eq_ignore_ascii_case(key.as_bytes()) {
            return Some(String::from_utf8_lossy(&attribute.value).trim().to_owned());
        }
    }
    None
}

fn clean_text(value: &str, max_chars: usize) -> String {
    let squeezed: String = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if squeezed.chars().count() > max_chars {
        squeezed.chars().take(max_chars).collect()
    } else {
        squeezed
    }
}

fn to_utc(ms: i64) -> Option<DateTime<Utc>> {
    Utc.timestamp_millis_opt(ms).single()
}

/// Parse a guide, keeping only programmes that overlap `[now - lookback, now + future]`.
pub fn parse(
    xml: &str,
    now: DateTime<Utc>,
    lookback_hours: i64,
    future_hours: i64,
) -> Result<Epg, ConnectorError> {
    let text = xml.trim_start_matches('\u{feff}');
    let earliest_stop = now.timestamp_millis() - lookback_hours * 3_600_000;
    let latest_start = now.timestamp_millis() + future_hours * 3_600_000;

    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(false);

    let mut epg = Epg::default();
    let mut root_seen = false;
    let mut current_channel: Option<(String, String)> = None;
    let mut current_programme: Option<(String, String, String, String)> = None;
    let mut capture: Option<&'static str> = None;
    let mut buffer = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                let name = String::from_utf8_lossy(event.name().as_ref()).to_ascii_lowercase();
                if !root_seen {
                    root_seen = true;
                    if name != "tv" {
                        return Err(ConnectorError::Config(format!(
                            "unexpected XMLTV root element <{name}>"
                        )));
                    }
                }
                match name.as_str() {
                    "channel" => {
                        current_channel =
                            Some((attr_value(&event, "id").unwrap_or_default(), String::new()));
                    }
                    "programme" => {
                        current_programme = Some((
                            attr_value(&event, "channel").unwrap_or_default(),
                            attr_value(&event, "start").unwrap_or_default(),
                            attr_value(&event, "stop").unwrap_or_default(),
                            String::new(),
                        ));
                    }
                    "display-name" if current_channel.is_some() => {
                        capture = Some("display-name");
                        buffer.clear();
                    }
                    "title" if current_programme.is_some() && capture.is_none() => {
                        capture = Some("title");
                        buffer.clear();
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(event)) => {
                if capture.is_some() {
                    buffer.push_str(&String::from_utf8_lossy(&event));
                }
            }
            Ok(Event::CData(event)) => {
                if capture.is_some() {
                    buffer.push_str(&String::from_utf8_lossy(&event));
                }
            }
            Ok(Event::End(event)) => {
                let name = String::from_utf8_lossy(event.name().as_ref()).to_ascii_lowercase();
                match name.as_str() {
                    "display-name" if capture == Some("display-name") => {
                        if let Some((id, display)) = current_channel.as_mut() {
                            if display.is_empty() {
                                *display = clean_text(&buffer, 120);
                            }
                            let _ = id;
                        }
                        capture = None;
                    }
                    "title" if capture == Some("title") => {
                        if let Some((_, _, _, title)) = current_programme.as_mut() {
                            if title.is_empty() {
                                *title = clean_text(&buffer, 200);
                            }
                        }
                        capture = None;
                    }
                    "channel" => {
                        if let Some((id, display)) = current_channel.take() {
                            if !id.is_empty() {
                                epg.channels.push(EpgChannel {
                                    id,
                                    display_name: display,
                                });
                            }
                        }
                        capture = None;
                    }
                    "programme" => {
                        if let Some((channel_id, start, stop, title)) = current_programme.take() {
                            let start_ms = parse_xmltv_time(&start);
                            let stop_ms = parse_xmltv_time(&stop);
                            match (start_ms, stop_ms) {
                                (Some(start_ms), Some(stop_ms))
                                    if stop_ms > earliest_stop
                                        && start_ms < latest_start
                                        && !channel_id.is_empty()
                                        && !title.is_empty() =>
                                {
                                    if let (Some(starts_at), Some(ends_at)) =
                                        (to_utc(start_ms), to_utc(stop_ms))
                                    {
                                        epg.programmes.push(EpgProgramme {
                                            channel_id,
                                            title,
                                            starts_at,
                                            ends_at,
                                        });
                                    } else {
                                        epg.skipped += 1;
                                    }
                                }
                                _ => epg.skipped += 1,
                            }
                        }
                        capture = None;
                    }
                    _ => {}
                }
            }
            Ok(_) => {}
            Err(err) => {
                return Err(ConnectorError::Config(format!(
                    "XMLTV guide could not be parsed: {err}"
                )));
            }
        }
    }

    Ok(epg)
}
