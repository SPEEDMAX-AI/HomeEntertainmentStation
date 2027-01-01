//! M3U playlist parsing (v0.2). Same rules as the old launcher's parser: `#EXTM3U` required,
//! attributes from `#EXTINF`, `#EXTGRP` fallback for the group, VLC-style `|User-Agent=...` pipe
//! options stripped (a player cannot honour them), duplicates dropped by URL.

use hes_connector_api::ConnectorError;

/// Group used when an entry names none (same string the old launcher stored).
pub const DEFAULT_GROUP: &str = "未分组";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct M3uChannel {
    pub name: String,
    pub group: String,
    pub tvg_id: String,
    pub tvg_name: String,
    pub tvg_logo: String,
    /// `tvg-chno` when the playlist carries one.
    pub number: Option<u32>,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct M3u {
    pub channels: Vec<M3uChannel>,
    /// `x-tvg-url` / `url-tvg` from the `#EXTM3U` header, when it is an http(s) URL.
    pub epg_url: Option<String>,
}

fn attr(line: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    let value = rest[..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_owned())
    }
}

/// Split `#EXTINF:-1 tvg-id="x",Display Name` into (attributes, display name). The comma that
/// separates them is the last one outside quotes.
fn split_extinf(line: &str) -> (&str, &str) {
    let body = line.trim_start_matches('#').trim_start();
    let body = body.strip_prefix("EXTINF:").unwrap_or(body);
    let mut in_quotes = false;
    let mut last_comma = None;
    for (index, ch) in body.char_indices() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => last_comma = Some(index),
            _ => {}
        }
    }
    match last_comma {
        Some(index) => (&body[..index], body[index + 1..].trim()),
        None => (body, ""),
    }
}

pub fn parse(text: &str) -> Result<M3u, ConnectorError> {
    let cleaned = text.trim_start_matches('\u{feff}');
    let trimmed = cleaned.trim_start();
    if !trimmed.starts_with("#EXTM3U") {
        return Err(ConnectorError::Config(
            "response is not an M3U playlist (missing #EXTM3U header)".to_owned(),
        ));
    }

    let mut epg_url = None;
    if let Some(header) = trimmed.lines().next() {
        for key in ["x-tvg-url", "url-tvg"] {
            if let Some(value) = attr(header, key) {
                if value.starts_with("http://") || value.starts_with("https://") {
                    epg_url = Some(value);
                    break;
                }
            }
        }
    }

    struct Pending {
        name: String,
        group: String,
        tvg_id: String,
        tvg_name: String,
        tvg_logo: String,
        number: Option<u32>,
    }

    let mut channels: Vec<M3uChannel> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut pending: Option<Pending> = None;
    let mut pending_group: Option<String> = None;

    for raw in cleaned.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("#EXTINF") {
            let (attrs, display) = split_extinf(line);
            let tvg_name = attr(attrs, "tvg-name").unwrap_or_default();
            let name = if display.is_empty() {
                tvg_name.clone()
            } else {
                display.to_owned()
            };
            pending = Some(Pending {
                name,
                group: attr(attrs, "group-title").unwrap_or_default(),
                tvg_id: attr(attrs, "tvg-id").unwrap_or_default(),
                tvg_name,
                tvg_logo: attr(attrs, "tvg-logo").unwrap_or_default(),
                number: attr(attrs, "tvg-chno").and_then(|value| value.parse::<u32>().ok()),
            });
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXTGRP:") {
            pending_group = Some(rest.trim().to_owned());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        // A URL line, possibly with VLC-style pipe options we cannot honour.
        let url = line.split('|').next().unwrap_or("").trim().to_owned();
        if url.is_empty() || !seen.insert(url.clone()) {
            pending = None;
            pending_group = None;
            continue;
        }
        let pending = pending.take();
        let mut group = pending
            .as_ref()
            .map(|p| p.group.clone())
            .unwrap_or_default();
        if group.is_empty() {
            group = pending_group.take().unwrap_or_default();
        }
        pending_group = None;
        let (name, tvg_id, tvg_name, tvg_logo, number) = match pending {
            Some(p) => (p.name, p.tvg_id, p.tvg_name, p.tvg_logo, p.number),
            None => (
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                None,
            ),
        };
        let name = if name.is_empty() {
            if tvg_name.is_empty() {
                url.clone()
            } else {
                tvg_name.clone()
            }
        } else {
            name
        };
        let group = if group.is_empty() {
            DEFAULT_GROUP.to_owned()
        } else {
            group
        };
        channels.push(M3uChannel {
            name,
            group,
            tvg_id,
            tvg_name,
            tvg_logo,
            number,
            url,
        });
    }

    if channels.is_empty() {
        return Err(ConnectorError::Config(
            "the playlist contains no channels".to_owned(),
        ));
    }
    Ok(M3u { channels, epg_url })
}
