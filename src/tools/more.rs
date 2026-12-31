use super::*;
use crate::logic::{chance, dates, more::{self, Change}, show};
use crate::logic::habits::{self, Habit};
use chrono::NaiveDate;
use std::f32::consts::TAU;

pub struct Fractions(String, String, char);
impl Default for Fractions {
    fn default() -> Self {
        Fractions("1 1/2".into(), "2/3".into(), '+')
    }
}
impl Tool for Fractions {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let field = |ui: &mut Ui, t: &mut String, name| ui.add(egui::TextEdit::singleline(t).font(egui::FontId::proportional(18.0)).desired_width(130.0)).named(name);
        field(ui, &mut self.0, "First fraction");
        choice(ui, &mut self.2, &[('+', "+"), ('−', "−"), ('×', "×"), ('÷', "÷")]);
        field(ui, &mut self.1, "Second fraction");
        ui.weak("Such as 3/4, 1 3/4 or 0.75");
        let (Some(a), Some(b)) = (more::fraction(&self.0), more::fraction(&self.1)) else { return problem(ui, "One of them is not a fraction") };
        let Some(r) = more::work(a, self.2, b) else { return problem(ui, "Nothing can be divided by 0") };
        let (top, mixed) = more::written(r);
        answer(ui, cx, &mixed);
        row(ui, cx, "Fraction", &top);
        row(ui, cx, "Decimal", &show(r.0 as f64 / r.1 as f64));
        row(ui, cx, "Percent", &format!("{} %", show(r.0 as f64 / r.1 as f64 * 100.0)));
    }
}

pub struct Shapes(u8, [String; 3]);
impl Default for Shapes {
    fn default() -> Self {
        Shapes(0, ["3", "4", "5"].map(String::from))
    }
}
impl Tool for Shapes {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        choice(ui, &mut self.0, &[(0, "Triangle"), (1, "Circle, ball"), (2, "Rectangle, box"), (3, "Cylinder, cone")]);
        ui.add_space(4.0);
        let names: &[&str] = [&["Side a", "Side b", "Side c"][..], &["Radius"], &["Width", "Length", "Height"], &["Radius", "Height"]][self.0 as usize];
        let v: Vec<Option<f64>> = names.iter().zip(&mut self.1).map(|(n, t)| number(ui, n, t, "").filter(|x| *x > 0.0)).collect();
        let Some(v) = v.into_iter().collect::<Option<Vec<f64>>>() else { return problem(ui, "Every size has to be a number above 0") };
        ui.add_space(6.0);
        let pi = std::f64::consts::PI;
        let mut out = |name: &str, x: f64| row(ui, cx, name, &show(x));
        match (self.0, &v[..]) {
            (0, &[a, b, c]) => match more::triangle(a, b, c) {
                Some((area, high, angles)) => {
                    out("Area", area);
                    out("Around", a + b + c);
                    out("Height on c", high);
                    ["Angle at A", "Angle at B", "Angle at C"].iter().zip(angles).for_each(|(n, x)| row(ui, cx, n, &format!("{}°", show((x * 100.0).round() / 100.0))));
                }
                None => problem(ui, "These sides do not meet: two together must be longer than the third"),
            },
            (1, &[r]) => {
                out("Circle: area", pi * r * r);
                out("Circle: around", 2.0 * pi * r);
                out("Ball: volume", 4.0 / 3.0 * pi * r * r * r);
                out("Ball: surface", 4.0 * pi * r * r);
            }
            (2, &[a, b, c]) => {
                out("Area", a * b);
                out("Around", 2.0 * (a + b));
                out("Diagonal", a.hypot(b));
                out("Box: volume", a * b * c);
                out("Box: surface", 2.0 * (a * b + a * c + b * c));
            }
            (3, &[r, h]) => {
                out("Cyl.: volume", pi * r * r * h);
                out("Cyl.: surface", 2.0 * pi * r * (r + h));
                out("Cone: volume", pi * r * r * h / 3.0);
                out("Cone: surface", pi * r * (r + r.hypot(h)));
            }
            _ => {}
        }
    }
}

pub struct Grades(String);
impl Default for Grades {
    fn default() -> Self {
        Grades("Maths 85 2\nHistory 72\nArt 94".into())
    }
}
impl Tool for Grades {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.weak("One on each line. A second number says how much it counts.");
        area(ui, "grades", &mut self.0, "Maths 85 2", 10);
        let (a, bad) = more::grades(&self.0);
        if let Some(a) = a {
            answer(ui, cx, &show((a * 100.0).round() / 100.0));
        }
        if !bad.is_empty() {
            problem(ui, &format!("No number in line {}", bad.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")));
        }
    }
}

#[derive(Default)]
pub struct Compare(String, String, bool);
impl Tool for Compare {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let rows = if cx.narrow { 5 } else { 8 };
        area(ui, "a", &mut self.0, "First text", rows);
        area(ui, "b", &mut self.1, "Second text", rows);
        if self.0.is_empty() && self.1.is_empty() {
            return;
        }
        let Some(all) = more::compare(&self.0, &self.1) else { return problem(ui, "These texts are too long and too different") };
        let count = |c| all.iter().filter(|l| l.0 == c).count();
        let (gone, new) = (count(Change::Gone), count(Change::New));
        ui.strong(if gone + new == 0 { "Both are the same".into() } else { format!("{gone} lines only in the first, {new} only in the second") });
        ui.checkbox(&mut self.2, "Only the differences");
        let lines: Vec<_> = all.iter().filter(|l| !self.2 || l.0 != Change::Same).collect();
        let green = if ui.visuals().dark_mode { Color32::from_rgb(0x7E, 0xD9, 0x8B) } else { Color32::from_rgb(0x1B, 0x7A, 0x34) };
        egui::ScrollArea::both().id_salt("lines").max_height(360.0).auto_shrink([false, true]).show_rows(ui, 16.0, lines.len(), |ui, r| {
            for (c, l) in &lines[r] {
                let (sign, colour) = match c {
                    Change::Same => (' ', cx.colours.dim),
                    Change::Gone => ('−', ui.visuals().error_fg_color),
                    Change::New => ('+', green),
                };
                ui.add(egui::Label::new(RichText::new(format!("{sign} {l}")).monospace().color(colour)).extend());
            }
        });
    }
}

#[derive(Default)]
pub struct Letters(String);
impl Tool for Letters {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        area(ui, "text", &mut self.0, "Write or paste a text", 7);
        let v = more::letters(&self.0);
        let all: usize = v.iter().map(|x| x.1).sum();
        egui::ScrollArea::vertical().id_salt("letters").max_height(380.0).show(ui, |ui| {
            for (c, n) in v.iter().take(60) {
                ui.horizontal(|ui| {
                    side(ui, 24.0, RichText::new(c.to_string()).monospace().strong());
                    side(ui, 110.0, RichText::new(format!("{n}  ({:.1} %)", *n as f64 * 100.0 / all as f64)).color(cx.colours.dim));
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), egui::Sense::hover());
                    ui.painter().rect_filled(egui::Rect::from_min_size(r.min, vec2(r.width() * *n as f32 / v[0].1 as f32, 10.0)), 3.0, cx.colours.accent);
                });
            }
        });
    }
}

#[derive(Default)]
pub struct Table(String);
impl Tool for Table {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        area(ui, "table", &mut self.0, "Paste cells from a spreadsheet, or a CSV text", 8);
        if !self.0.trim().is_empty() {
            result(ui, cx, "markdown", &more::markdown(&more::cells(&self.0)), 10);
        }
    }
}

/// How long one spin takes.
const SPIN: f64 = 4.0;
pub struct Wheel {
    text: String,
    /// When it began to turn, from where, and how far.
    spin: Option<(f64, f32, f32)>,
    angle: f32,
    out: Option<String>,
}
impl Default for Wheel {
    fn default() -> Self {
        Wheel { text: "Pizza\nPasta\nSoup\nSalad\nRice\nPancakes".into(), spin: None, angle: 0.0, out: None }
    }
}
impl Tool for Wheel {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let all: Vec<String> = self.text.lines().map(str::trim).filter(|l| !l.is_empty()).take(40).map(String::from).collect();
        let n = all.len().max(1);
        let slice = TAU / n as f32;
        let size = ui.available_width().min(320.0);
        ui.vertical_centered(|ui| {
            let (r, resp) = ui.allocate_exact_size(vec2(size, size), egui::Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Wheel"));
            let (c, radius) = (r.center(), size / 2.0 - 12.0);
            let at = |a: f32, d: f32| c + vec2(a.sin(), -a.cos()) * d;
            for (i, name) in all.iter().enumerate() {
                let from = self.angle + i as f32 * slice;
                let shade = [0.55, 0.38, 0.24][if i % 2 == 1 { 1 } else if i == n - 1 && n % 2 == 1 && n > 1 { 2 } else { 0 }];
                // In small steps, because a wide slice is not convex.
                let steps = (slice / 0.1).ceil().max(1.0) as usize;
                for k in 0..steps {
                    let (a, b) = (from + slice * k as f32 / steps as f32, from + slice * (k + 1) as f32 / steps as f32);
                    ui.painter().add(egui::Shape::convex_polygon(vec![c, at(a, radius), at(b + 0.002, radius)], cx.colours.accent.gamma_multiply(shade), egui::Stroke::NONE));
                }
                let short: String = if name.chars().count() > 14 { name.chars().take(13).chain(['…']).collect() } else { name.clone() };
                let g = ui.painter().layout_no_wrap(short, egui::FontId::proportional(if n > 16 { 10.0 } else { 14.0 }), cx.colours.text);
                let (mid, high) = (from + slice / 2.0, g.size().y / 2.0);
                let turn = mid - TAU / 4.0;
                let start = at(mid, radius * 0.94 - g.size().x) - egui::emath::Rot2::from_angle(turn) * vec2(0.0, high);
                ui.painter().add(egui::epaint::TextShape::new(start, g, cx.colours.text).with_angle(turn));
            }
            ui.painter().circle_filled(c, 9.0, cx.colours.text);
            let top = c - vec2(0.0, radius - 6.0);
            ui.painter().add(egui::Shape::convex_polygon(vec![top, top + vec2(-10.0, -18.0), top + vec2(10.0, -18.0)], cx.colours.text, egui::Stroke::NONE));
            ui.add_space(4.0);
            let free = self.spin.is_none() && all.len() > 1;
            let hit = ui.add_enabled_ui(free, |ui| main_button(ui, "Spin")).inner;
            if (hit || resp.clicked()) && free {
                // Chance picks the winner first; the wheel then stops there.
                let win = chance::below(n as u64) as usize;
                let inside = 0.15 + 0.7 * chance::below(1000) as f32 / 1000.0;
                let end = -(win as f32 + inside) * slice;
                self.spin = Some((cx.now, self.angle, (end - self.angle).rem_euclid(TAU) + TAU * 5.0));
                self.out = None;
            }
        });
        if let Some((start, from, far)) = self.spin {
            let t = ((cx.now - start) / SPIN).clamp(0.0, 1.0) as f32;
            self.angle = from + far * (1.0 - (1.0 - t).powi(3));
            if t >= 1.0 {
                self.spin = None;
                self.angle = self.angle.rem_euclid(TAU);
                let i = ((-self.angle).rem_euclid(TAU) / slice) as usize;
                self.out = all.get(i.min(n - 1)).cloned();
            }
            ui.ctx().request_repaint();
        }
        if let Some(t) = &self.out {
            answer(ui, cx, t);
        }
        ui.add_enabled_ui(self.spin.is_none(), |ui| area(ui, "names", &mut self.text, "One thing on each line", 6));
    }
}

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    /// Until when.
    Wait(f64),
    Go(f64),
    Early,
}
#[derive(Default)]
pub struct Reaction(Phase, Vec<f64>);
impl Tool for Reaction {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Phase::Wait(t) = self.0 {
            if cx.now >= t {
                self.0 = Phase::Go(cx.now);
            }
            ui.ctx().request_repaint();
        }
        let (fill, words) = match self.0 {
            Phase::Idle if self.1.is_empty() => (cx.colours.raised, "Press here to begin".into()),
            Phase::Idle => (cx.colours.raised, format!("{:.0} ms\nPress to go on", self.1.last().unwrap_or(&0.0) * 1000.0)),
            Phase::Wait(_) => (Color32::from_rgb(0x8C, 0x2F, 0x2F), "Wait for green".into()),
            Phase::Go(_) => (Color32::from_rgb(0x2B, 0x7D, 0x3C), "Now!".into()),
            Phase::Early => (cx.colours.raised, "Too early\nPress to try again".to_string()),
        };
        let plain = matches!(self.0, Phase::Idle | Phase::Early);
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 240.0), egui::Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Reaction"));
        ui.painter().rect_filled(r, 12.0, fill);
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, words, egui::FontId::proportional(26.0), if plain { cx.colours.text } else { Color32::WHITE });
        // The press counts, not the release.
        if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.any_pressed()) || resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Space)) {
            self.0 = match self.0 {
                Phase::Idle | Phase::Early => Phase::Wait(cx.now + 1.5 + chance::below(3000) as f64 / 1000.0),
                Phase::Wait(_) => Phase::Early,
                Phase::Go(t) => {
                    self.1.push(cx.now - t);
                    Phase::Idle
                }
            };
            ui.ctx().request_repaint();
        }
        if !self.1.is_empty() {
            ui.add_space(6.0);
            let ms = |x: f64| format!("{:.0} ms", x * 1000.0);
            row(ui, cx, "Average", &ms(self.1.iter().sum::<f64>() / self.1.len() as f64));
            row(ui, cx, "Best", &ms(self.1.iter().copied().fold(f64::MAX, f64::min)));
            row(ui, cx, "Tries", &self.1.len().to_string());
            if ui.button("Start over").clicked() {
                self.1.clear();
            }
        }
        ui.weak("Screen and mouse add some milliseconds of their own.");
    }
}

pub struct Typing {
    which: usize,
    text: String,
    start: Option<f64>,
    done: Option<(f64, f64)>,
}
impl Default for Typing {
    fn default() -> Self {
        Typing { which: chance::below(more::SENTENCES.len() as u64) as usize, text: String::new(), start: None, done: None }
    }
}
impl Tool for Typing {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let want = more::SENTENCES[self.which];
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = ui.available_width();
        let mut got = self.text.chars();
        for c in want.chars() {
            let (colour, line) = match got.next() {
                Some(g) if g == c => (cx.colours.dim, egui::Stroke::NONE),
                Some(_) => (ui.visuals().error_fg_color, egui::Stroke::new(1.5, ui.visuals().error_fg_color)),
                None => (cx.colours.text, egui::Stroke::NONE),
            };
            job.append(&c.to_string(), 0.0, egui::TextFormat { font_id: egui::FontId::proportional(20.0), color: colour, underline: line, ..Default::default() });
        }
        ui.add(egui::Label::new(job).selectable(false));
        ui.add_space(6.0);
        let e = ui.add_enabled(self.done.is_none(), egui::TextEdit::multiline(&mut self.text).hint_text("Type the sentence. The clock starts with the first letter.").font(egui::FontId::proportional(18.0)).desired_rows(3).desired_width(f32::INFINITY)).named("Your text");
        self.text.retain(|c| c != '\n');
        if e.changed() && self.start.is_none() && !self.text.is_empty() {
            self.start = Some(cx.now);
        }
        if let (Some(s), None) = (self.start, self.done) && self.text.chars().count() >= want.chars().count() {
            self.done = Some(more::typing(want, &self.text, cx.now - s));
        }
        if let Some((speed, right)) = self.done {
            answer(ui, cx, &format!("{speed:.0} words a minute"));
            ui.label(format!("{:.0} % of the letters were right", (right * 100.0).floor()));
        }
        if ui.button("Another sentence").clicked() {
            *self = Typing { which: (self.which + 1) % more::SENTENCES.len(), text: String::new(), start: None, done: None };
        }
    }
}

#[derive(Default)]
pub struct Shopping(String);
impl Tool for Shopping {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut all: Vec<(String, bool)> = cx.get("shopping").and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
        ui.horizontal(|ui| {
            let e = ui.add(egui::TextEdit::singleline(&mut self.0).hint_text("Milk, bread, eggs").desired_width((ui.available_width() - 64.0).min(320.0)));
            let enter = e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button("Add").clicked() || enter {
                let new = std::mem::take(&mut self.0);
                all.extend(new.split([',', '\n']).map(str::trim).filter(|t| !t.is_empty()).map(|t| (t.chars().take(100).collect(), false)));
                if enter {
                    e.request_focus();
                }
            }
        });
        let mut gone = None;
        // What is in the basket stands below.
        for done in [false, true] {
            for (i, x) in all.iter_mut().enumerate().filter(|x| x.1.1 == done) {
                ui.horizontal(|ui| {
                    ui.set_min_height(if cx.narrow { 34.0 } else { 26.0 });
                    let t = RichText::new(&x.0).size(16.0);
                    let t = if done { t.strikethrough().color(cx.colours.dim) } else { t };
                    let w = ui.available_width() - 40.0;
                    ui.allocate_ui_with_layout(vec2(w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.set_width(w);
                        let mut on = done;
                        if ui.add(egui::Checkbox::new(&mut on, t)).changed() {
                            x.1 = on;
                        }
                    });
                    if ui.button("×").on_hover_text("Remove").clicked() {
                        gone = Some(i);
                    }
                });
            }
        }
        if let Some(i) = gone {
            all.remove(i);
        }
        if all.is_empty() {
            ui.weak("The list is empty. It stays on this device until you change it.");
        }
        ui.horizontal(|ui| {
            if all.iter().any(|x| x.1) && ui.button("Remove what is ticked").clicked() {
                all.retain(|x| !x.1);
            }
            if !all.is_empty() && ui.button("Copy the list").clicked() {
                cx.copy(ui.ctx(), all.iter().filter(|x| !x.1).map(|x| x.0.as_str()).collect::<Vec<_>>().join("\n"));
            }
        });
        cx.set("shopping", serde_json::to_string(&all).unwrap_or_default());
    }
}

pub struct Countdown(String, NaiveDate);
impl Default for Countdown {
    fn default() -> Self {
        Countdown(String::new(), dates::today())
    }
}
impl Tool for Countdown {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let today = dates::today();
        let mut all: Vec<(String, NaiveDate)> = cx.get("days").and_then(|t| serde_json::from_str::<Vec<(String, String)>>(t).ok()).unwrap_or_default().into_iter().filter_map(|(n, d)| Some((n, d.parse().ok()?))).collect();
        let mut gone = None;
        for (i, (name, d)) in all.iter().enumerate() {
            let n = (*d - today).num_days();
            egui::Frame::new().fill(cx.colours.raised).corner_radius(8).inner_margin(12).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("×").on_hover_text("Remove").clicked() {
                            gone = Some(i);
                        }
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.label(RichText::new(match n {
                                0 => "Today".into(),
                                1 => "Tomorrow".into(),
                                -1 => "Yesterday".into(),
                                n if n > 0 => format!("{n} days"),
                                n => format!("{} days ago", -n),
                            }).size(24.0).family(egui::FontFamily::Name(hexa_ui::BOLD.into())));
                            ui.add(egui::Label::new(name).truncate());
                            ui.weak(dates::long(*d));
                        });
                    });
                });
            });
        }
        if let Some(i) = gone {
            all.remove(i);
        }
        ui.add_space(6.0);
        ui.add(egui::TextEdit::singleline(&mut self.0).hint_text("What happens then?").desired_width(240.0));
        time::date(ui, "On", &mut self.1);
        ui.add_enabled_ui(!self.0.trim().is_empty(), |ui| {
            if main_button(ui, "Add the day") {
                all.push((std::mem::take(&mut self.0).trim().chars().take(100).collect(), self.1));
                all.sort_by_key(|x| x.1);
            }
        });
        cx.set("days", serde_json::to_string(&all.iter().map(|x| (&x.0, x.1.to_string())).collect::<Vec<_>>()).unwrap_or_default());
    }
}

pub struct Moon(NaiveDate);
impl Default for Moon {
    fn default() -> Self {
        Moon(dates::today())
    }
}
impl Tool for Moon {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        time::date(ui, "Evening of", &mut self.0);
        let Some(t) = self.0.and_hms_opt(20, 0, 0) else { return };
        let p = more::moon(t);
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(170.0, 170.0), egui::Sense::hover());
            let (c, size) = (r.center(), 76.0);
            ui.painter().circle_filled(c, size, Color32::from_gray(48));
            // Lit from the right while it grows, as seen from the north. Line by line, with the edge of the shadow as an ellipse.
            let edge = (p as f32 * TAU).cos();
            for y in -150..=150 {
                let y = y as f32 / 2.0;
                let half = (size * size - y * y).max(0.0).sqrt();
                let (a, b) = if p < 0.5 { (edge * half, half) } else { (-half, -edge * half) };
                ui.painter().hline(c.x + a..=c.x + b, c.y + y, egui::Stroke::new(0.8, Color32::from_gray(225)));
            }
        });
        answer(ui, cx, more::moon_name(p));
        row(ui, cx, "Lit", &format!("{:.0} %", more::lit(p) * 100.0));
        for (name, at) in [("Full moon", 0.5), ("New moon", 0.0)] {
            if let Some(d) = t.checked_add_signed(chrono::Duration::minutes((more::until(p, at) * 1440.0) as i64)) {
                row(ui, cx, name, &dates::long(d.date()));
            }
        }
        ui.weak("Worked out from the average month of the moon, so a day can be off by one. South of the equator the picture is the other way round.");
    }
}

/// What is typed, how many weeks back, and which habit is about to be removed.
#[derive(Default)]
pub struct Habits(String, i64, Option<usize>);
impl Tool for Habits {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let today = dates::today();
        let mut all: Vec<Habit> = cx.get("habits").and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
        ui.horizontal(|ui| {
            let e = ui.add(egui::TextEdit::singleline(&mut self.0).hint_text("Read, walk, drink water").desired_width((ui.available_width() - 64.0).min(320.0))).named("New habit");
            let enter = e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button("Add").clicked() || enter) && !self.0.trim().is_empty() {
                all.push(Habit { name: self.0.trim().chars().take(60).collect(), days: Default::default() });
                self.0.clear();
            }
        });
        ui.add_space(6.0);
        let week = habits::week(today - chrono::Duration::days(self.1 * 7));
        ui.horizontal(|ui| {
            if ui.button("<").on_hover_text("The week before").named("The week before").clicked() {
                self.1 += 1;
            }
            if ui.add_enabled(self.1 > 0, egui::Button::new(">")).named("The next week").clicked() {
                self.1 -= 1;
            }
            ui.label(match self.1 {
                0 => "This week".into(),
                1 => "Last week".into(),
                _ => format!("Week of {}", dates::long(week[0])),
            });
        });
        let mut gone = None;
        let side = ((ui.available_width().min(420.0) - 6.0 * 6.0) / 7.0).min(44.0);
        for (i, h) in all.iter_mut().enumerate() {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(RichText::new(&h.name).size(16.0)).truncate());
            });
            let (now, best) = (h.row(today), h.best());
            ui.weak(format!("{now} in a row, longest {best}, {} in all", h.days.len()));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for d in week {
                    let on = h.days.contains(&d);
                    let name = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"][chrono::Datelike::weekday(&d).num_days_from_monday() as usize];
                    let mut t = RichText::new(name);
                    if d == today {
                        t = t.strong().underline();
                    }
                    let b = egui::Button::selectable(on, t).min_size(vec2(side, 36.0));
                    // Nobody has done anything tomorrow yet.
                    let r = ui.add_enabled(d <= today, b);
                    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, d <= today, on, format!("{}, {}", h.name, dates::long(d))));
                    if r.clicked() {
                        h.flip(d);
                    }
                }
            });
            ui.horizontal(|ui| {
                if self.2 == Some(i) {
                    ui.label("Remove it with all its days?");
                    if ui.button("Remove").clicked() {
                        gone = Some(i);
                    }
                    if ui.button("Keep").clicked() {
                        self.2 = None;
                    }
                } else if ui.small_button("Remove…").clicked() {
                    self.2 = Some(i);
                }
            });
        }
        if let Some(i) = gone {
            all.remove(i);
            self.2 = None;
        }
        if all.is_empty() {
            ui.weak("Add what you want to do every day. It stays on this device.");
        }
        cx.set("habits", serde_json::to_string(&all).unwrap_or_default());
    }
}
