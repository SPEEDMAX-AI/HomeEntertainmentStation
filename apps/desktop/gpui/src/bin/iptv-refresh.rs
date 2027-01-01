//! Headless IPTV refresh: fetches every playlist's M3U + XMLTV guide and rewrites
//! the SQLite database the app reads (`~/.local/share/Relay TV/iptv.db` on Linux,
//! `%APPDATA%\Relay TV\iptv.db` on Windows).
//!
//!   cargo run --release --bin iptv-refresh            # default db location
//!   cargo run --release --bin iptv-refresh <db-path>

#[path = "../iptv_refresh.rs"]
mod iptv_refresh;

use std::path::PathBuf;

fn main() {
    let arg = std::env::args().nth(1);
    let db = match arg {
        Some(path) => PathBuf::from(path),
        None => match iptv_refresh::default_db_path() {
            Some(path) => path,
            None => {
                eprintln!("no iptv.db found; pass a path or set RELAY_TV_IPTV_DB");
                std::process::exit(2);
            }
        },
    };
    println!("db: {}", db.display());
    match iptv_refresh::refresh(&db) {
        Ok(reports) => {
            for report in reports {
                println!(
                    "playlist {} ({}) from {}: channels total={} added={} removed={}",
                    report.name,
                    report.id,
                    report.playlist_url,
                    report.channels.total,
                    report.channels.added,
                    report.channels.removed
                );
                if let Some(epg) = &report.epg {
                    println!(
                        "  epg {}: channels={} programs={} skipped={}",
                        report.epg_url.as_deref().unwrap_or(""), epg.channels, epg.programs, report.epg_skipped
                    );
                }
            }
        }
        Err(error) => {
            eprintln!("refresh failed: {error:#}");
            std::process::exit(1);
        }
    }
}
