use super::*;
use crate::logic::picture::{self, Kind};

pub const KINDS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "ico"];

/// A picture on the screen, no larger than graphics cards allow.
pub fn texture(ctx: &egui::Context, img: &image::DynamicImage) -> egui::TextureHandle {
    let small = if img.width().max(img.height()) > 900 { img.thumbnail(900, 900) } else { img.clone() }.to_rgba8();
    let size = [small.width() as usize, small.height() as usize];
    ctx.load_texture("picture", egui::ColorImage::from_rgba_unmultiplied(size, &small), egui::TextureOptions::LINEAR)
}

pub struct Change {
    img: Option<(String, usize, image::DynamicImage, egui::TextureHandle)>,
    size: (u32, u32),
    kind: Kind,
    quality: u8,
    keep: bool,
    /// How large the file gets, worked out once for each choice.
    made: Option<((u32, u32), Kind, u8, Result<Vec<u8>, String>)>,
    bad: Option<String>,
}
impl Default for Change {
    fn default() -> Self {
        Change { img: None, size: (0, 0), kind: Kind::Jpeg, quality: 85, keep: true, made: None, bad: None }
    }
}
impl Tool for Change {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some((n, b)) = cx.file.take() {
            match picture::open(&b) {
                Ok(i) => {
                    self.size = (i.width(), i.height());
                    let t = texture(ui.ctx(), &i);
                    (self.img, self.made, self.bad) = (Some((n, b.len(), i, t)), None, None);
                }
                Err(e) => self.bad = Some(e),
            }
        }
        if main_button(ui, "Choose a picture…") {
            cx.pick = Some(KINDS);
        }
        if let Some(e) = &self.bad {
            problem(ui, e);
        }
        let Some((name, bytes, img, tex)) = &self.img else {
            ui.weak("Or drop one here. The new file has only the picture: no place, camera or other hidden notes.");
            return;
        };
        let (w, h) = (img.width(), img.height());
        ui.add(egui::Image::new(tex).max_size(vec2(ui.available_width(), 240.0)));
        ui.label(format!("{name}: {w} × {h}, {}", picture::size(*bytes as u64)));
        ui.horizontal_wrapped(|ui| {
            let old = self.size;
            ui.add(egui::DragValue::new(&mut self.size.0).range(1..=20_000).prefix("Width ")).named("Width");
            ui.add(egui::DragValue::new(&mut self.size.1).range(1..=20_000).prefix("Height ")).named("Height");
            ui.checkbox(&mut self.keep, "Keep the shape");
            if self.keep {
                let fit = |a: u32, b: u32, c: u32| ((a as u64 * b as u64 + c as u64 / 2) / c.max(1) as u64).clamp(1, 20_000) as u32;
                if self.size.0 != old.0 {
                    self.size.1 = fit(self.size.0, h, w);
                } else if self.size.1 != old.1 {
                    self.size.0 = fit(self.size.1, w, h);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for p in [100, 75, 50, 25] {
                if ui.button(format!("{p} %")).clicked() {
                    self.size = ((w * p / 100).max(1), (h * p / 100).max(1));
                }
            }
            for side in [1920, 1080, 512] {
                if ui.button(format!("{side} wide")).clicked() {
                    self.size = (side, ((side as u64 * h as u64) / w as u64).max(1) as u32);
                }
            }
        });
        choice(ui, &mut self.kind, &picture::KINDS.map(|k| (k.0, k.1)));
        if self.kind == Kind::Jpeg {
            ui.add(egui::Slider::new(&mut self.quality, 10..=100).text("quality"));
        }
        if self.kind == Kind::Ico {
            ui.weak("Has all sizes that Windows uses, from 16 to 256.");
        }
        // Not while a slider moves: large pictures take a moment.
        let want = (self.size, self.kind, self.quality);
        if !ui.input(|i| i.pointer.any_down()) && self.made.as_ref().is_none_or(|m| (m.0, m.1, m.2) != want) {
            self.made = Some((want.0, want.1, want.2, picture::save(img, self.size, self.kind, self.quality)));
        }
        match &self.made {
            Some((.., Ok(b))) => {
                ui.label(format!("The new file has {}.", picture::size(b.len() as u64)));
                if main_button(ui, "Save…") {
                    let ext = picture::KINDS.iter().find(|k| k.0 == self.kind).map_or("png", |k| k.2);
                    let stem = name.rsplit_once('.').map_or(name.as_str(), |x| x.0);
                    cx.save = Some((format!("{stem} {}x{}.{ext}", self.size.0, self.size.1), b.clone()));
                }
            }
            Some((.., Err(e))) => problem(ui, e),
            None => {}
        }
    }
}
