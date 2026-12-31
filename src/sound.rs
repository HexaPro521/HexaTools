//! Sounds, all computed here: tones, a metronome, hiss to fall asleep with, and the bell of the timers.
//! The bell is counted in the sound itself, so that it also rings while a browser has put the page to sleep.

use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wave {
    Sine, Triangle, Square, Saw,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hiss {
    /// All pitches alike, softer above, and much softer above.
    White, Pink, Brown,
}

pub struct Synth {
    rate: f64,
    pub tone: Option<(f32, Wave, f32)>,
    /// Beats in a minute, and how many until the strong one.
    pub beat: Option<(f32, u32)>,
    pub hiss: Option<(Hiss, f32)>,
    /// Seconds until each bell, with a number to stop it by.
    pub bells: Vec<(u64, f64)>,
    phase: f64,
    /// Loudness follows slowly, or it would click.
    soft: [f32; 2],
    since: f64,
    pub count: u32,
    seed: u32,
    pink: [f32; 3],
    brown: f32,
}
static SYNTH: Mutex<Synth> = Mutex::new(Synth::new());

impl Default for Synth {
    fn default() -> Self {
        Self::new()
    }
}
impl Synth {
    pub const fn new() -> Synth {
        Synth { rate: 48000.0, tone: None, beat: None, hiss: None, bells: vec![], phase: 0.0, soft: [0.0; 2], since: 1e9, count: 0, seed: 0x1234_5678, pink: [0.0; 3], brown: 0.0 }
    }
    pub fn busy(&self) -> bool {
        self.tone.is_some() || self.beat.is_some() || self.hiss.is_some() || !self.bells.is_empty() || self.soft.iter().any(|s| *s > 1e-4)
    }
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
    fn next(&mut self) -> f32 {
        let dt = 1.0 / self.rate;
        let slow = (dt * 60.0) as f32;
        let mut x = 0.0;
        self.soft[0] += (self.tone.map_or(0.0, |t| t.2) - self.soft[0]) * slow;
        if let Some((f, w, _)) = self.tone.or((self.soft[0] > 1e-4).then_some((440.0, Wave::Sine, 0.0))) {
            self.phase = (self.phase + f as f64 * dt).fract();
            let p = self.phase as f32;
            x += self.soft[0] * match w {
                Wave::Sine => (p * std::f32::consts::TAU).sin(),
                Wave::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
                Wave::Square => if p < 0.5 { 0.5 } else { -0.5 },
                Wave::Saw => p - 0.5,
            };
        }
        if let Some((bpm, bar)) = self.beat {
            let every = 60.0 / bpm.max(1.0) as f64;
            self.since += dt;
            if self.since >= every {
                self.since = if self.since > every * 2.0 { 0.0 } else { self.since - every };
                self.count = if bar == 0 { 0 } else { self.count % bar + 1 };
            }
            let t = self.since as f32;
            if t < 0.05 {
                let f = if self.count == 1 { 1760.0 } else { 1046.0 };
                x += (t * f * std::f32::consts::TAU).sin() * (-t * 90.0).exp() * 0.8;
            }
        } else {
            (self.since, self.count) = (1e9, 0);
        }
        self.soft[1] += (self.hiss.map_or(0.0, |h| h.1) - self.soft[1]) * slow * 0.2;
        if self.soft[1] > 1e-4 {
            let w = self.noise();
            self.pink = [0.997 * self.pink[0] + 0.029 * w, 0.985 * self.pink[1] + 0.032 * w, 0.95 * self.pink[2] + 0.048 * w];
            self.brown = (self.brown + 0.02 * w) * 0.998;
            x += self.soft[1] * match self.hiss.map_or(Hiss::Brown, |h| h.0) {
                Hiss::White => w * 0.25,
                Hiss::Pink => (self.pink.iter().sum::<f32>() + w * 0.05) * 1.2,
                Hiss::Brown => self.brown * 2.2,
            };
        }
        for b in &mut self.bells {
            b.1 -= dt;
            // Three short tones, a pause, and again.
            let t = -b.1;
            if t > 0.0 {
                let k = t % 1.2;
                if k < 0.6 {
                    let q = (k % 0.2) as f32;
                    x += (q * 988.0 * std::f32::consts::TAU).sin() * (q * 200.0).min(1.0) * (1.0 - q / 0.2) * 0.6;
                }
            }
        }
        // Nobody is there: it does not ring for ever.
        self.bells.retain(|b| b.1 > -60.0);
        x.tanh()
    }
    pub fn fill(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.rate = rate;
        for f in out.chunks_mut(channels.max(1)) {
            f.fill(self.next());
        }
    }
}

/// Changes what is heard, and opens the speaker when there is something. Says whether there is one.
pub fn set(f: impl FnOnce(&mut Synth)) -> bool {
    let busy = {
        let mut s = SYNTH.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut s);
        s.busy()
    };
    !busy || speaker::open()
}
pub fn count() -> u32 {
    SYNTH.lock().map_or(0, |s| s.count)
}

#[cfg(not(target_arch = "wasm32"))]
mod speaker {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::cell::RefCell;
    thread_local! {
        static STREAM: RefCell<Option<cpal::Stream>> = const { RefCell::new(None) };
    }
    pub fn open() -> bool {
        // Tests must not make a noise.
        if cfg!(test) || std::env::var_os("HEXATOOLS_SILENT").is_some() {
            return true;
        }
        STREAM.with_borrow_mut(|s| {
            if s.is_none() {
                *s = start();
            }
            s.is_some()
        })
    }
    fn start() -> Option<cpal::Stream> {
        let dev = cpal::default_host().default_output_device()?;
        let cfg = dev.default_output_config().ok()?;
        if cfg.sample_format() != cpal::SampleFormat::F32 {
            return None;
        }
        let config: cpal::StreamConfig = cfg.into();
        let (ch, rate) = (config.channels as usize, config.sample_rate as f64);
        let s = dev.build_output_stream(config, move |o: &mut [f32], _: &cpal::OutputCallbackInfo| match super::SYNTH.lock() {
            Ok(mut m) => m.fill(o, ch, rate),
            Err(_) => o.fill(0.0),
        }, |_| {}, None).ok()?;
        s.play().ok()?;
        Some(s)
    }
}
#[cfg(target_arch = "wasm32")]
mod speaker {
    pub fn open() -> bool {
        crate::web::sound(|o, rate| if let Ok(mut m) = super::SYNTH.lock() { m.fill(o, 1, rate) })
    }
}

/// The nearest note, such as A4, and how far off it is in hundredths of a half tone.
pub fn note(f: f32) -> (String, i32) {
    let n = 69.0 + 12.0 * (f / 440.0).log2();
    let k = n.round();
    let name = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][(k as i32).rem_euclid(12) as usize];
    (format!("{name}{}", (k as i32).div_euclid(12) - 1), ((n - k) * 100.0).round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn loud(v: &[f32]) -> f32 {
        v.iter().fold(0.0, |a, x| a.max(x.abs()))
    }
    #[test]
    fn heard_when_it_should_be() {
        let mut s = Synth::new();
        let mut b = vec![0.0; 48000];
        s.fill(&mut b, 1, 48000.0);
        assert_eq!(loud(&b), 0.0);
        s.tone = Some((440.0, Wave::Sine, 0.5));
        s.fill(&mut b, 1, 48000.0);
        let turns = b[24000..].windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        assert!((219..=221).contains(&turns), "{turns}");
        s.tone = None;
        s.fill(&mut b, 1, 48000.0);
        assert!(!s.busy());
        // 120 beats in a minute are two in a second, and the first of three is strong.
        s.beat = Some((120.0, 3));
        let mut seen = vec![];
        for _ in 0..8 {
            s.fill(&mut b[..12000], 1, 48000.0);
            seen.push((s.count, loud(&b[..12000]) > 0.2));
        }
        assert_eq!(seen, [(1, true), (1, false), (2, true), (2, false), (3, true), (3, false), (1, true), (1, false)]);
        s.beat = None;
        s.bells = vec![(1, 1.0)];
        s.fill(&mut b, 1, 48000.0);
        assert!(loud(&b) < 1e-3);
        s.fill(&mut b, 1, 48000.0);
        assert!(loud(&b) > 0.2);
        s.bells.clear();
        for h in [Hiss::White, Hiss::Pink, Hiss::Brown] {
            s.hiss = Some((h, 0.8));
            (0..3).for_each(|_| s.fill(&mut b, 1, 48000.0));
            assert!((0.05..0.99).contains(&loud(&b)), "{h:?} {}", loud(&b));
        }
        assert_eq!((note(440.0), note(261.63).0.as_str()), (("A4".into(), 0), "C4"));
    }
}
