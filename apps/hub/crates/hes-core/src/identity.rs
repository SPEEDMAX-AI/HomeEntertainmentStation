//! Identity rules (D1): the hub owns item ids, and a renamed file is recognised again by its
//! fingerprint - size plus the hash of the first and last chunk. No path is ever an id.

use crate::ids::CanonicalId;
use crate::kind::ItemKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Bytes read from each end of a file to build a fingerprint.
pub const FINGERPRINT_CHUNK: usize = 64 * 1024;

/// Material identity of a local file. Cheap to compute: two reads, no full scan.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileFingerprint {
    pub size: u64,
    pub head_hash: String,
    pub tail_hash: String,
}

impl FileFingerprint {
    /// Build a fingerprint from the size and up to [`FINGERPRINT_CHUNK`] bytes from each end.
    pub fn from_parts(size: u64, head: &[u8], tail: &[u8]) -> Self {
        let head = &head[..head.len().min(FINGERPRINT_CHUNK)];
        let tail = &tail[tail.len().saturating_sub(FINGERPRINT_CHUNK)..];
        Self {
            size,
            head_hash: fnv1a_hex(head),
            tail_hash: fnv1a_hex(tail),
        }
    }

    /// Stable string form used as the lookup key in the store.
    pub fn key(&self) -> String {
        format!("{}:{}:{}", self.size, self.head_hash, self.tail_hash)
    }
}

/// FNV-1a 64-bit, hex encoded. Deterministic across platforms and runs, which is all a
/// fingerprint needs; it is not a security hash.
pub fn fnv1a_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Canonical form used when comparing titles (domain 02 §2.5).
///
/// NFKC, lowercase, strip diacritics, every non-alphanumeric character becomes one space,
/// collapse whitespace, trim.
pub fn compare_form(input: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let nfkc: String = input.nfkc().collect();
    let decomposed: String = nfkc.nfd().collect();
    let mut out = String::with_capacity(decomposed.len());
    for ch in decomposed.chars() {
        // Drop combining marks (the accents), keep the base letters.
        if unicode_normalization::char::is_combining_mark(ch) {
            continue;
        }
        for lower in ch.to_lowercase() {
            if lower.is_alphanumeric() {
                out.push(lower);
            } else if !out.ends_with(' ') {
                out.push(' ');
            }
        }
    }
    out.trim().to_owned()
}

/// Normalise a path into the key shape connectors use, so the same file keeps the same native
/// key across platforms: lower case, NFC, forward slashes, no trailing slash.
pub fn normalize_path_key(path: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let normalized: String = path.nfc().collect::<String>().replace('\\', "/");
    normalized.trim_end_matches('/').to_lowercase().to_owned()
}

/// Providers whose ids are strong anchors, in the order they win.
pub const STRONG_ANCHORS: [&str; 4] = ["tmdb", "imdb", "tvdb", "anidb"];

/// Compute the merge identity (domain 02 §2.4):
///
/// * a strong anchor when there is one -> `c:tmdb:movie:550`
/// * otherwise a content hash -> `c:h:<hash>` over kind + compared title + year
///
/// The kind is part of the hash on purpose: otherwise a movie and a series with the same name
/// would merge into one item.
pub fn canonical_id(
    kind: ItemKind,
    external_ids: &BTreeMap<String, String>,
    title: &str,
    release_year: Option<u16>,
) -> CanonicalId {
    for provider in STRONG_ANCHORS {
        if let Some(value) = external_ids.get(provider) {
            let value = value.trim().to_lowercase();
            if !value.is_empty() {
                return CanonicalId::new(format!("c:{}:{}:{}", provider, kind.as_key(), value));
            }
        }
    }
    let basis = format!(
        "{}:{}:{}",
        kind.as_key(),
        compare_form(title),
        release_year
            .map(|year| year.to_string())
            .unwrap_or_default()
    );
    CanonicalId::new(format!("c:h:{}", fnv1a_hex(basis.as_bytes())))
}
