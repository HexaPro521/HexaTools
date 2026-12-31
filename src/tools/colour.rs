use super::*;
use crate::logic::colour::{self, Rgb};

fn patch(ui: &mut Ui, cx: &mut Cx, c: Rgb, size: egui::Vec2) -> bool {
    let (r, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let t = colour::hex(c);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Copy {t}")));
    ui.painter().rect_filled(r, 6.0, rgb(c));
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_stroke(r, 6.0, egui::Stroke::new(2.0, cx.colours.text), egui::StrokeKind::Inside);
    }
    let on = if colour::contrast(c, [0; 3]) > colour::contrast(c, [255; 3]) { Color32::BLACK } else { Color32::WHITE };
    if size.x > 58.0 {
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, &t, egui::FontId::monospace(11.5), on);
    }
    let hit = resp.on_hover_text(&t).clicked();
    if hit {
        cx.copy(ui.ctx(), t);
    }
    hit
}
/// A colour that can be written in any way, or mixed.
fn field(ui: &mut Ui, label: &str, c: &mut Rgb, t: &mut String) {
    ui.horizontal(|ui| {
        if ui.color_edit_button_srgb(c).named(label).changed() || t.is_empty() {
            *t = colour::hex(*c);
        }
        let l = ui.label(label);
        if ui.add(egui::TextEdit::singleline(t).font(egui::TextStyle::Monospace).desired_width(180.0)).labelled_by(l.id).changed() && let Some(n) = colour::read(t) {
            *c = n;
        }
    });
    if colour::read(t).is_none() {
        problem(ui, "Write it as #FFAA00, rgb(255, 170, 0), hsl(40, 100%, 50%) or a name such as teal.");
    }
}

pub struct Colours(Rgb, String);
impl Default for Colours {
    fn default() -> Self {
        Colours([0xFF, 0xA0, 0x2F], String::new())
    }
}
impl Tool for Colours {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        field(ui, "Colour", &mut self.0, &mut self.1);
        let c = self.0;
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 90.0), egui::Sense::hover());
        ui.painter().rect_filled(r, 8.0, rgb(c));
        let p = |x: f64| (x * 100.0).round();
        let ([h, s, l], [h2, s2, v], k) = (colour::hsl(c), colour::hsv(c), colour::cmyk(c).map(p));
        row(ui, cx, "HEX", &colour::hex(c));
        row(ui, cx, "RGB", &format!("rgb({}, {}, {})", c[0], c[1], c[2]));
        row(ui, cx, "HSL", &format!("hsl({:.0}, {}%, {}%)", h, p(s), p(l)));
        row(ui, cx, "HSV", &format!("{:.0}°, {}%, {}%", h2, p(s2), p(v)));
        row(ui, cx, "CMYK", &format!("{}%, {}%, {}%, {}%", k[0], k[1], k[2], k[3]));
        ui.add_space(6.0);
        for (name, all) in colour::matching(c) {
            ui.weak(name);
            let w = ((ui.available_width() + 6.0) / all.len() as f32 - 6.0).min(110.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                all.iter().for_each(|c| _ = patch(ui, cx, *c, vec2(w, 36.0)));
            });
        }
        ui.weak("Click a colour to copy it.");
    }
}

pub struct Contrast(Rgb, String, Rgb, String);
impl Default for Contrast {
    fn default() -> Self {
        Contrast([0x33, 0x33, 0x33], String::new(), [0xFF; 3], String::new())
    }
}
impl Tool for Contrast {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        field(ui, "Text", &mut self.0, &mut self.1);
        field(ui, "Background", &mut self.2, &mut self.3);
        egui::Frame::new().fill(rgb(self.2)).corner_radius(8).inner_margin(16).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Large words").size(24.0).color(rgb(self.0)));
            ui.label(RichText::new("And a line of small text, as in a letter or on a website.").color(rgb(self.0)));
        });
        let c = colour::contrast(self.0, self.2);
        answer(ui, cx, &format!("{c:.2} : 1"));
        for (name, need) in [("Small text", 4.5), ("Large text", 3.0), ("Small text, very good", 7.0), ("Signs and buttons", 3.0)] {
            ui.horizontal(|ui| {
                ui.label(if c >= need { "✓" } else { "×" });
                ui.label(format!("{name}: needs {need}"));
            });
        }
        if ui.button("Swap").clicked() {
            std::mem::swap(&mut self.0, &mut self.2);
            std::mem::swap(&mut self.1, &mut self.3);
        }
    }
}

#[derive(Default)]
pub struct OfPicture(Option<(egui::TextureHandle, Vec<Rgb>)>, Option<String>);
impl Tool for OfPicture {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some((_, b)) = cx.file.take() {
            match crate::logic::picture::open(&b) {
                Ok(i) => *self = OfPicture(Some((super::pictures::texture(ui.ctx(), &i), colour::main_colours(&i.to_rgba8(), 8))), None),
                Err(e) => self.1 = Some(e),
            }
        }
        if main_button(ui, "Choose a picture…") {
            cx.pick = Some(super::pictures::KINDS);
        }
        if let Some(e) = &self.1 {
            problem(ui, e);
        }
        let Some((t, all)) = &self.0 else { return drop(ui.weak("Or drop one here.")) };
        ui.add(egui::Image::new(t).max_size(vec2(ui.available_width(), 280.0)));
        ui.horizontal_wrapped(|ui| all.iter().for_each(|c| _ = patch(ui, cx, *c, vec2(74.0, 48.0))));
        if ui.button("Copy all").clicked() {
            cx.copy(ui.ctx(), all.iter().map(|c| colour::hex(*c)).collect::<Vec<_>>().join(", "));
        }
    }
}
