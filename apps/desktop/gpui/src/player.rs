//! Live TV playback.
//!
//! The stream itself is decoded by two ffmpeg child processes: one pipes raw BGRA
//! video frames up to the UI (each frame becomes a GPUI image), the other pipes PCM
//! for the cpal mixer in `sound` so TV audio and UI key sounds share one device.

use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::sound;

/// Video is decoded at a fixed 16:9 surface; the stream is letterboxed into it so the
/// UI can stretch the frame over the stage without knowing the source aspect ratio.
pub const VIDEO_W: u32 = 1280;
pub const VIDEO_H: u32 = 720;
const FRAME_BYTES: usize = (VIDEO_W * VIDEO_H * 4) as usize;
/// Upper bound on how fast frames are handed to the UI thread.
const FRAME_INTERVAL: Duration = Duration::from_millis(33);

pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

pub struct Player {
    video: Option<Child>,
    audio: Option<Child>,
    pub channel: Option<usize>,
    pub title: String,
    pub tuned_at: Option<Instant>,
}

/// Locates ffmpeg: first on `PATH`, then inside a WinGet package folder.
pub fn ffmpeg_path() -> Option<PathBuf> {
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let packages = PathBuf::from(local)
            .join("Microsoft")
            .join("WinGet")
            .join("Packages");
        if let Ok(entries) = std::fs::read_dir(&packages) {
            for entry in entries.flatten() {
                let folder = entry.file_name().to_string_lossy().to_lowercase();
                if folder.starts_with("gyan.ffmpeg") {
                    if let Some(found) = find_in(&entry.path(), name, 4) {
                        return Some(found);
                    }
                }
            }
        }
    }
    None
}

fn find_in(dir: &std::path::Path, name: &str, depth: usize) -> Option<PathBuf> {
    if depth == 0 {
        return None;
    }
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if path.is_file() && path.file_name().is_some_and(|file| file == name) {
            return Some(path);
        }
        if path.is_dir() {
            if let Some(found) = find_in(&path, name, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

impl Player {
    pub fn new() -> Self {
        Self {
            video: None,
            audio: None,
            channel: None,
            title: String::new(),
            tuned_at: None,
        }
    }

    /// Stops whatever is playing and tunes `url`. `on_frame` receives throttled frames,
    /// `on_error` receives a message when ffmpeg reports a failure.
    pub fn start<F, E>(
        &mut self,
        channel: usize,
        title: &str,
        url: &str,
        on_frame: F,
        on_error: E,
    ) where
        F: Fn(Frame) + Send + 'static,
        E: Fn(String) + Send + 'static,
    {
        self.stop();
        let Some(ffmpeg) = ffmpeg_path() else {
            on_error("FFMPEG NOT FOUND — INSTALL FFMPEG".to_string());
            return;
        };

        self.channel = Some(channel);
        self.title = title.to_string();
        self.tuned_at = Some(Instant::now());

        let filter = format!(
            "scale={VIDEO_W}:{VIDEO_H}:force_original_aspect_ratio=decrease,\
             pad={VIDEO_W}:{VIDEO_H}:(ow-iw)/2:(oh-ih)/2"
        );
        let spawned = Command::new(&ffmpeg)
            .args([
                "-hide_banner", "-loglevel", "error", "-nostdin", "-i", url, "-an", "-sn",
                "-dn", "-r", "30", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "bgra", "-",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        let mut video = match spawned {
            Ok(child) => child,
            Err(err) => {
                self.channel = None;
                self.tuned_at = None;
                on_error(format!("FFMPEG FAILED — {err}"));
                return;
            }
        };

        if let Some(mut stdout) = video.stdout.take() {
            std::thread::spawn(move || {
                let mut buffer = vec![0u8; FRAME_BYTES];
                let mut last = Instant::now() - FRAME_INTERVAL;
                loop {
                    if stdout.read_exact(&mut buffer).is_err() {
                        break;
                    }
                    if last.elapsed() < FRAME_INTERVAL {
                        continue;
                    }
                    last = Instant::now();
                    on_frame(Frame {
                        width: VIDEO_W,
                        height: VIDEO_H,
                        bgra: buffer.clone(),
                    });
                }
            });
        }
        if let Some(mut stderr) = video.stderr.take() {
            std::thread::spawn(move || {
                let mut text = String::new();
                let _ = stderr.read_to_string(&mut text);
                if let Some(line) = text.lines().rev().find(|line| !line.trim().is_empty()) {
                    let line: String = line.trim().chars().take(160).collect();
                    on_error(format!("STREAM ERROR — {line}"));
                }
            });
        }
        self.video = Some(video);

        let Some((rate, channels)) = sound::output_format() else {
            return;
        };
        let args = [
            "-hide_banner".to_string(),
            "-loglevel".to_string(),
            "error".to_string(),
            "-nostdin".to_string(),
            "-i".to_string(),
            url.to_string(),
            "-vn".to_string(),
            "-sn".to_string(),
            "-dn".to_string(),
            "-ac".to_string(),
            channels.to_string(),
            "-ar".to_string(),
            rate.to_string(),
            "-f".to_string(),
            "s16le".to_string(),
            "-".to_string(),
        ];
        let Ok(mut child) = Command::new(&ffmpeg)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };
        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            return;
        };
        self.audio = Some(child);
        std::thread::spawn(move || {
            let mut raw = vec![0u8; 8192];
            let mut samples: Vec<f32> = Vec::with_capacity(4096);
            let mut carry: Option<u8> = None;
            loop {
                let read = match stdout.read(&mut raw) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => read,
                };
                let mut slice = &raw[..read];
                if let Some(high) = carry.take() {
                    if !slice.is_empty() {
                        samples.push(i16::from_le_bytes([high, slice[0]]) as f32 / 32768.0);
                        slice = &slice[1..];
                    }
                }
                let pairs = slice.chunks_exact(2);
                let remainder = pairs.remainder().first().copied();
                for pair in pairs {
                    samples.push(i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.0);
                }
                carry = remainder;
                if !samples.is_empty() {
                    sound::pcm_push(&samples);
                    samples.clear();
                }
            }
        });
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.video.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(mut child) = self.audio.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        sound::pcm_clear();
        self.channel = None;
        self.tuned_at = None;
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}
