use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sound {
    Move,
    Edge,
    Ok,
    Back,
    Tab,
}

impl Sound {
    /// The name `shell:sound` prints (V0.2-MERGE: one line per sound, so QA can check the trigger
    /// table without hearing anything).
    pub fn name(self) -> &'static str {
        match self {
            Sound::Move => "move",
            Sound::Edge => "edge",
            Sound::Ok => "ok",
            Sound::Back => "back",
            Sound::Tab => "tab",
        }
    }
}

/// Whether sound is on, from the `HES_SOUND` value: `0`, `off` and `false` mute it
/// (`MOTION-SOUND.md`); anything else, including unset, leaves it on. While muted the shell
/// opens no output stream and prints no `shell:sound` line at all.
pub fn enabled(value: Option<&str>) -> bool {
    match value.map(|value| value.trim().to_ascii_lowercase()) {
        Some(value) if value == "0" || value == "off" || value == "false" => false,
        _ => true,
    }
}

/// `enabled` against the real environment.
pub fn enabled_now() -> bool {
    enabled(std::env::var("HES_SOUND").ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hes_sound_zero_off_and_false_mute_and_anything_else_does_not() {
        for muted in ["0", "off", "false", " OFF ", "False"] {
            assert!(!enabled(Some(muted)), "{muted:?} mutes");
        }
        for on in ["1", "on", "true", "", "yes"] {
            assert!(enabled(Some(on)), "{on:?} stays on");
        }
        assert!(enabled(None), "unset means sound is on");
    }

    #[test]
    fn every_sound_has_its_own_log_name() {
        assert_eq!(Sound::Move.name(), "move");
        assert_eq!(Sound::Edge.name(), "edge");
        assert_eq!(Sound::Ok.name(), "ok");
        assert_eq!(Sound::Back.name(), "back");
        assert_eq!(Sound::Tab.name(), "tab");
    }
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Triangle,
    Square,
}

#[derive(Clone, Copy)]
struct Tone {
    freq: (f32, f32),
    ms: f32,
    wave: Wave,
    gain: f32,
}

struct Active {
    tone: Tone,
    elapsed: u32,
    total: u32,
    phase: f32,
}

struct Mixer {
    sample_rate: f32,
    channels: usize,
    queue: Vec<Tone>,
    current: Option<Active>,
    /// TV audio waiting to be played, interleaved with `channels` samples per frame.
    pcm: VecDeque<f32>,
}

impl Mixer {
    fn new(sample_rate: f32, channels: usize) -> Self {
        Self {
            sample_rate,
            channels,
            queue: Vec::new(),
            current: None,
            pcm: VecDeque::new(),
        }
    }

    fn push(&mut self, tones: &[Tone]) {
        self.queue.extend_from_slice(tones);
    }

    fn next_sample(&mut self) -> f32 {
        loop {
            if self.current.is_none() {
                if self.queue.is_empty() {
                    return 0.0;
                }
                let tone = self.queue.remove(0);
                let total = ((tone.ms / 1000.0) * self.sample_rate).round().max(1.0) as u32;
                self.current = Some(Active {
                    tone,
                    elapsed: 0,
                    total,
                    phase: 0.0,
                });
            }

            let active = self.current.as_mut().unwrap();
            let t = active.elapsed as f32 / active.total as f32;
            let freq = active.tone.freq.0 + (active.tone.freq.1 - active.tone.freq.0) * t;
            active.phase += freq / self.sample_rate * std::f32::consts::TAU;
            let raw = match active.tone.wave {
                Wave::Sine => active.phase.sin(),
                Wave::Square => {
                    if active.phase.sin() >= 0.0 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Triangle => active.phase.sin().asin() * (2.0 / std::f32::consts::PI),
            };
            let attack = (active.elapsed as f32 / (0.004 * self.sample_rate)).min(1.0);
            let decay = (1.0 - t).powf(2.0);
            let sample = raw * attack * decay * active.tone.gain;

            active.elapsed += 1;
            if active.elapsed >= active.total {
                self.current = None;
            }
            return sample;
        }
    }

    /// Buffers decoded TV audio and drops the oldest frames once two seconds are queued,
    /// so picture and sound cannot drift far apart.
    fn push_pcm(&mut self, samples: &[f32]) {
        self.pcm.extend(samples.iter().copied());
        let channels = self.channels.max(1);
        // Keep the TV audio close to real time so it stays in step with the picture.
        let max = (self.sample_rate * channels as f32 * 0.3) as usize;
        if self.pcm.len() > max {
            let excess = self.pcm.len() - max;
            self.pcm.drain(..excess - excess % channels);
        }
    }

    /// Writes one block: TV audio plus the UI key tones on top.
    fn fill(&mut self, data: &mut [f32], channels: usize) {
        for frame in data.chunks_mut(channels) {
            let tone = self.next_sample();
            for out in frame.iter_mut() {
                *out = tone + self.pcm.pop_front().unwrap_or(0.0);
            }
        }
    }
}

static ENGINE: OnceLock<Option<Arc<Mutex<Mixer>>>> = OnceLock::new();
/// Sample rate and channel count the output device actually runs at.
static FORMAT: OnceLock<(u32, usize)> = OnceLock::new();

pub fn init() {
    ENGINE.get_or_init(|| {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let config = device.default_output_config().ok()?;
        let sample_rate = config.sample_rate().0 as f32;
        let channels = config.channels() as usize;
        let mixer = Arc::new(Mutex::new(Mixer::new(sample_rate, channels)));
        let _ = FORMAT.set((sample_rate as u32, channels));
        let writer = mixer.clone();

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_output_stream(
                &config.into(),
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    let mut mix = match writer.lock() {
                        Ok(guard) => guard,
                        Err(_) => return,
                    };
                    mix.fill(data, channels);
                },
                |_err| {},
                None,
            ),
            _ => return None,
        }
        .ok()?;

        stream.play().ok()?;
        std::mem::forget(stream);
        Some(mixer)
    });
}

fn tones(sound: Sound) -> Vec<Tone> {
    let t = |f0: f32, f1: f32, ms: f32, wave: Wave, gain: f32| Tone {
        freq: (f0, f1),
        ms,
        wave,
        gain,
    };
    match sound {
        Sound::Move => vec![t(880.0, 1180.0, 55.0, Wave::Triangle, 0.05)],
        Sound::Edge => vec![t(200.0, 160.0, 70.0, Wave::Square, 0.035)],
        Sound::Ok => vec![
            t(660.0, 660.0, 55.0, Wave::Sine, 0.08),
            t(990.0, 990.0, 80.0, Wave::Sine, 0.08),
        ],
        Sound::Back => vec![t(520.0, 320.0, 95.0, Wave::Sine, 0.06)],
        Sound::Tab => vec![
            t(520.0, 560.0, 45.0, Wave::Triangle, 0.05),
            t(700.0, 760.0, 45.0, Wave::Triangle, 0.05),
            t(880.0, 980.0, 60.0, Wave::Triangle, 0.05),
        ],
    }
}

/// Device format the audio decoder must match: `(sample_rate, channels)`.
pub fn output_format() -> Option<(u32, usize)> {
    FORMAT.get().copied()
}

/// Feeds decoded TV audio to the shared mixer.
pub fn pcm_push(samples: &[f32]) {
    if let Some(engine) = ENGINE.get().and_then(|engine| engine.as_ref()) {
        if let Ok(mut mixer) = engine.lock() {
            mixer.push_pcm(samples);
        }
    }
}

/// Drops any buffered TV audio, e.g. when switching channels.
pub fn pcm_clear() {
    if let Some(engine) = ENGINE.get().and_then(|engine| engine.as_ref()) {
        if let Ok(mut mixer) = engine.lock() {
            mixer.pcm.clear();
        }
    }
}

pub fn play(sound: Sound) {
    let Some(engine) = ENGINE.get().and_then(|e| e.as_ref()) else {
        return;
    };
    if let Ok(mut mixer) = engine.try_lock() {
        mixer.push(&tones(sound));
    }
    let _ = Duration::ZERO;
}

