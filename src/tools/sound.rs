use super::*;
use crate::sound::{self, Hiss, Wave};

const SILENT: &str = "No speaker can be used here";

pub struct Metronome {
    bpm: f32,
    bar: u32,
    on: bool,
    taps: Vec<f64>,
}
impl Default for Metronome {
    fn default() -> Self {
        Metronome { bpm: 100.0, bar: 4, on: false, taps: vec![] }
    }
}
impl Tool for Metronome {
    fn running(&self) -> bool {
        self.on
    }
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        huge(ui, &format!("{:.0}", self.bpm));
        let name = match self.bpm as u32 { 0..60 => "Largo", 60..76 => "Adagio", 76..108 => "Andante", 108..120 => "Moderato", 120..168 => "Allegro", _ => "Presto" };
        ui.vertical_centered(|ui| ui.weak(format!("beats in a minute, {name}")));
        let old = (self.bpm, self.bar, self.on);
        ui.spacing_mut().slider_width = (ui.available_width() - 130.0).clamp(100.0, 420.0);
        ui.add(egui::Slider::new(&mut self.bpm, 30.0..=250.0).step_by(1.0).text("speed"));
        ui.horizontal(|ui| {
            if main_button(ui, if self.on { "Stop" } else { "Start" }) {
                self.on = !self.on;
            }
            if ui.button("Tap the beat").clicked() {
                if self.taps.last().is_some_and(|t| cx.now - t > 2.5) {
                    self.taps.clear();
                }
                self.taps.push(cx.now);
                let t = &self.taps[self.taps.len().saturating_sub(6)..];
                if t.len() > 1 {
                    self.bpm = (60.0 * (t.len() - 1) as f64 / (t[t.len() - 1] - t[0]).max(0.01)).round().clamp(30.0, 250.0) as f32;
                }
            }
        });
        choice(ui, &mut self.bar, &[(0, "All alike"), (2, "2"), (3, "3"), (4, "4"), (5, "5"), (6, "6")]);
        if self.on && self.bar > 0 {
            let now = sound::count();
            ui.horizontal(|ui| for i in 1..=self.bar {
                let (r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), if i == now { 12.0 } else { 8.0 }, if i == now { cx.colours.accent } else { cx.colours.raised });
            });
            ui.ctx().request_repaint_after_secs(0.02);
        }
        if old != (self.bpm, self.bar, self.on) && !sound::set(|s| s.beat = self.on.then_some((self.bpm, self.bar))) {
            self.on = false;
            cx.say(SILENT);
        }
    }
}

pub struct Tone {
    f: f32,
    wave: Wave,
    loud: f32,
    on: bool,
}
impl Default for Tone {
    fn default() -> Self {
        Tone { f: 440.0, wave: Wave::Sine, loud: 0.3, on: false }
    }
}
impl Tool for Tone {
    fn running(&self) -> bool {
        self.on
    }
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let old = (self.f, self.wave, self.loud, self.on);
        huge(ui, &format!("{:.0} Hz", self.f));
        let (n, off) = sound::note(self.f);
        ui.vertical_centered(|ui| ui.weak(if off == 0 { n } else { format!("{n} {off:+}") }));
        ui.spacing_mut().slider_width = (ui.available_width() - 170.0).clamp(100.0, 420.0);
        ui.add(egui::Slider::new(&mut self.f, 20.0..=20000.0).logarithmic(true).suffix(" Hz").text("pitch"));
        ui.add(egui::Slider::new(&mut self.loud, 0.02..=1.0).text("loudness").show_value(false));
        choice(ui, &mut self.wave, &[(Wave::Sine, "Soft"), (Wave::Triangle, "Clear"), (Wave::Square, "Hollow"), (Wave::Saw, "Sharp")]);
        ui.horizontal(|ui| {
            if main_button(ui, if self.on { "Stop" } else { "Play" }) {
                self.on = !self.on;
            }
            for (t, k) in [("Half tone lower", -1.0), ("Half tone higher", 1.0)] {
                if ui.button(t).clicked() {
                    self.f = (self.f * 2f32.powf(k / 12.0)).clamp(20.0, 20000.0);
                }
            }
        });
        ui.weak("Strings of a guitar");
        ui.horizontal_wrapped(|ui| for (t, f) in [("E", 82.41), ("A", 110.0), ("D", 146.83), ("G", 196.0), ("B", 246.94), ("e", 329.63)] {
            if ui.button(t).clicked() {
                (self.f, self.on) = (f, true);
            }
        });
        ui.weak("Start softly, above all with headphones.");
        if old != (self.f, self.wave, self.loud, self.on) && !sound::set(|s| s.tone = self.on.then_some((self.f, self.wave, self.loud * 0.8))) {
            self.on = false;
            cx.say(SILENT);
        }
    }
}

pub struct Noise {
    kind: Hiss,
    loud: f32,
    on: bool,
    /// Minutes until it stops, and when that is.
    minutes: u32,
    end: Option<f64>,
}
impl Default for Noise {
    fn default() -> Self {
        Noise { kind: Hiss::Brown, loud: 0.4, on: false, minutes: 0, end: None }
    }
}
impl Tool for Noise {
    fn running(&self) -> bool {
        self.on
    }
    fn tick(&mut self, ctx: &egui::Context, cx: &mut Cx) {
        let Some(e) = self.end else { return };
        if cx.now >= e {
            (self.on, self.end) = (false, None);
            sound::set(|s| s.hiss = None);
        } else {
            ctx.request_repaint_after_secs((e - cx.now).min(5.0) as f32);
        }
    }
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let old = (self.kind, self.loud, self.on, self.minutes);
        choice(ui, &mut self.kind, &[(Hiss::Brown, "Deep, like a waterfall"), (Hiss::Pink, "Soft, like rain"), (Hiss::White, "Bright, like a radio")]);
        ui.add(egui::Slider::new(&mut self.loud, 0.02..=1.0).text("loudness").show_value(false));
        choice(ui, &mut self.minutes, &[(0, "Until I stop it"), (15, "15 min"), (30, "30 min"), (60, "1 h"), (120, "2 h")]);
        if hexa_ui::primary_sized(ui, &hexa_ui::TOOLS, if self.on { "Stop" } else { "Play" }, vec2(140.0, 40.0)).clicked() {
            self.on = !self.on;
        }
        if let Some(e) = self.end {
            ui.weak(format!("Stops in {}", crate::logic::dates::span(e - cx.now)));
        }
        if old != (self.kind, self.loud, self.on, self.minutes) {
            if old.2 != self.on || old.3 != self.minutes {
                self.end = (self.on && self.minutes > 0).then(|| cx.now + self.minutes as f64 * 60.0);
            }
            if !sound::set(|s| s.hiss = self.on.then_some((self.kind, self.loud))) {
                self.on = false;
                cx.say(SILENT);
            }
        }
    }
}
