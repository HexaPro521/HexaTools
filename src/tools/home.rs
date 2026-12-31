use super::*;
use crate::logic::{money, number as read, show, units};

pub struct Price(Vec<(String, String)>);
impl Default for Price {
    fn default() -> Self {
        Price(vec![("2.49".into(), "500".into()), ("4.19".into(), "1000".into())])
    }
}
impl Tool for Price {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let each: Vec<Option<f64>> = self.0.iter().map(|(p, a)| read(p).zip(read(a)).filter(|x| x.1 > 0.0).map(|(p, a)| p / a)).collect();
        let best = each.iter().flatten().copied().reduce(f64::min);
        let mut gone = None;
        let many = self.0.len();
        for (i, (p, a)) in self.0.iter_mut().enumerate() {
            let win = each[i].is_some() && each[i] == best;
            egui::Frame::new().fill(if win { cx.colours.select } else { cx.colours.raised }).corner_radius(8).inner_margin(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{}", (b'A' + i as u8) as char));
                    ui.label("Price");
                    ui.add(egui::TextEdit::singleline(p).desired_width(70.0)).named("Price");
                    ui.label("for");
                    ui.add(egui::TextEdit::singleline(a).desired_width(70.0)).named("Amount");
                    ui.weak("g, ml or pieces");
                    if many > 2 && ui.button("×").on_hover_text("Remove").clicked() {
                        gone = Some(i);
                    }
                });
                if let (Some(e), Some(b)) = (each[i], best) {
                    let more = if win { "the cheapest".into() } else if b > 0.0 { format!("{:.0} % more", (e / b - 1.0) * 100.0) } else { String::new() };
                    ui.label(format!("{} for 100, {} for 1000: {more}", money(e * 100.0), money(e * 1000.0)));
                }
            });
        }
        if let Some(i) = gone {
            self.0.remove(i);
        }
        if many < 8 && ui.button("One more").clicked() {
            self.0.push(Default::default());
        }
    }
}

pub struct Kitchen {
    x: String,
    from: usize,
    to: usize,
    what: usize,
}
impl Default for Kitchen {
    fn default() -> Self {
        Kitchen { x: "1".into(), from: 0, to: 5, what: 2 }
    }
}
impl Tool for Kitchen {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal_wrapped(|ui| units::CUPS.iter().enumerate().for_each(|(i, c)| _ = ui.selectable_value(&mut self.what, i, c.0)));
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.x).desired_width(80.0)).named("Amount");
            for (id, at) in [("from", &mut self.from), ("to", &mut self.to)] {
                egui::ComboBox::from_id_salt(id).selected_text(units::SPOONS[*at].0).show_ui(ui, |ui| units::SPOONS.iter().enumerate().for_each(|(i, u)| _ = ui.selectable_value(at, i, u.0))).response.named(id);
                if id == "from" {
                    ui.label("in");
                }
            }
        });
        let Some(x) = fraction(&self.x) else { return problem(ui, "Write a number such as 1.5 or 1 1/2") };
        let y = units::cook(x, self.from, self.to, units::CUPS[self.what].1);
        answer(ui, cx, &format!("{} {}", show((y * 100.0).round() / 100.0), units::SPOONS[self.to].0));
        ui.weak("US cups and spoons. Weights are for loosely filled cups; a scale is always more exact.");
    }
}
/// Reads `1 1/2`, `½` and usual numbers.
fn fraction(t: &str) -> Option<f64> {
    let t = t.trim().replace('½', " 1/2").replace('¼', " 1/4").replace('¾', " 3/4").replace('⅓', " 1/3").replace('⅔', " 2/3");
    if !t.contains('/') {
        return read(&t);
    }
    t.split_whitespace().map(|p| match p.split_once('/') {
        Some((a, b)) => Some(read(a)? / read(b).filter(|b| *b != 0.0)?),
        None => read(p),
    }).sum()
}

pub struct Recipe {
    text: String,
    from: u32,
    to: u32,
}
impl Default for Recipe {
    fn default() -> Self {
        Recipe { text: "250 g flour\n1/2 l milk\n3 eggs\n1 1/2 spoons sugar\nsalt".into(), from: 4, to: 6 }
    }
}
/// Multiplies the first amount in a line, and the second one in `2-3 eggs`.
pub fn scale(line: &str, k: f64) -> String {
    let c: Vec<char> = line.chars().collect();
    let Some(a) = c.iter().position(|c| c.is_ascii_digit() || "½¼¾⅓⅔".contains(*c)) else { return line.into() };
    let part = |x: char| x.is_ascii_digit() || "½¼¾⅓⅔.,/".contains(x);
    let mut z = a;
    while z < c.len() && (part(c[z]) || c[z] == ' ' && c.get(z + 1).is_some_and(|n| part(*n)) && c[z + 1..].iter().take_while(|x| part(**x)).any(|x| "/½¼¾⅓⅔".contains(*x))) {
        z += 1;
    }
    while z > a && ".,/".contains(c[z - 1]) {
        z -= 1;
    }
    let t = |r: &[char]| r.iter().collect::<String>();
    let Some(x) = fraction(&t(&c[a..z])) else { return line.into() };
    let y = x * k;
    let (whole, rest) = (y.floor(), y - y.floor());
    // Fractions where the recipe had some, or where they are exact and small.
    let nice = [(0.25, "1/4"), (1.0 / 3.0, "1/3"), (0.5, "1/2"), (2.0 / 3.0, "2/3"), (0.75, "3/4")].iter().find(|f| (f.0 - rest).abs() < 0.02 && y < 10.0);
    let n = match nice {
        Some((_, f)) if whole == 0.0 => f.to_string(),
        Some((_, f)) => format!("{whole} {f}"),
        None => show(if y >= 20.0 { y.round() } else { (y * 10.0).round() / 10.0 }),
    };
    let after = t(&c[z..]);
    let after = match after.strip_prefix(['-', '–']) { Some(r) if r.starts_with(|c: char| c.is_ascii_digit()) => format!("-{}", scale(r, k)), _ => after };
    t(&c[..a]) + &n + &after
}
impl Tool for Recipe {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal_wrapped(|ui| {
            ui.label("The recipe is for");
            ui.add(egui::DragValue::new(&mut self.from).range(1..=200)).named("People in the recipe");
            ui.label("and I cook for");
            ui.add(egui::DragValue::new(&mut self.to).range(1..=200)).named("People at the table");
        });
        area(ui, "in", &mut self.text, "One thing on each line", 9);
        let k = self.to as f64 / self.from as f64;
        result(ui, cx, "out", &self.text.lines().map(|l| scale(l, k)).collect::<Vec<_>>().join("\n"), 9);
    }
}

pub struct Fuel {
    f: [String; 4],
    miles: bool,
    there_and_back: bool,
}
impl Default for Fuel {
    fn default() -> Self {
        Fuel { f: ["250", "7", "1.70", "2"].map(String::from), miles: false, there_and_back: false }
    }
}
impl Tool for Fuel {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let old = self.miles;
        choice(ui, &mut self.miles, &[(false, "Kilometres and litres"), (true, "Miles and US gallons")]);
        if old != self.miles {
            self.f = if self.miles { ["150", "30", "3.50", "2"] } else { ["250", "7", "1.70", "2"] }.map(String::from);
        }
        let [d, u, p, n] = &mut self.f;
        let d = number(ui, "Distance", d, if self.miles { "miles" } else { "km" });
        let u = number(ui, "Fuel use", u, if self.miles { "mpg" } else { "l per 100 km" });
        let p = number(ui, "Price", p, if self.miles { "a gallon" } else { "a litre" });
        let n = number(ui, "People", n, "");
        ui.checkbox(&mut self.there_and_back, "There and back");
        let (Some(d), Some(u), Some(p), Some(n)) = (d, u, p, n) else { return };
        if u <= 0.0 || n < 1.0 {
            return problem(ui, "These numbers do not make a trip");
        }
        let d = d * if self.there_and_back { 2.0 } else { 1.0 };
        let fuel = if self.miles { d / u } else { d * u / 100.0 };
        answer(ui, cx, &money(fuel * p));
        row(ui, cx, "For each", &money(fuel * p / n));
        row(ui, cx, "Fuel", &format!("{:.1} {}", fuel, if self.miles { "gallons" } else { "litres" }));
    }
}

pub struct Bmi {
    height: f64,
    weight: f64,
    us: bool,
}
impl Default for Bmi {
    fn default() -> Self {
        Bmi { height: 172.0, weight: 68.0, us: false }
    }
}
impl Tool for Bmi {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        choice(ui, &mut self.us, &[(false, "cm and kg"), (true, "feet and pounds")]);
        if self.us {
            let inches = self.height / 2.54;
            let (mut ft, mut inch, mut lb) = ((inches / 12.0).floor(), inches % 12.0, self.weight / 0.45359237);
            ui.horizontal(|ui| {
                let mut hit = ui.add(egui::DragValue::new(&mut ft).range(2.0..=8.0).suffix(" ft")).named("Feet").changed();
                hit |= ui.add(egui::DragValue::new(&mut inch).range(0.0..=11.9).max_decimals(1).suffix(" in")).named("Inches").changed();
                if hit {
                    self.height = (ft * 12.0 + inch) * 2.54;
                }
                if ui.add(egui::DragValue::new(&mut lb).range(40.0..=900.0).max_decimals(0).suffix(" lb")).named("Weight").changed() {
                    self.weight = lb * 0.45359237;
                }
            });
        } else {
            ui.add(egui::Slider::new(&mut self.height, 100.0..=220.0).step_by(1.0).suffix(" cm").text("height"));
            ui.add(egui::Slider::new(&mut self.weight, 25.0..=250.0).step_by(0.5).suffix(" kg").text("weight"));
        }
        let m2 = (self.height / 100.0).powi(2);
        let b = self.weight / m2;
        let name = match b { b if b < 18.5 => "underweight", b if b < 25.0 => "normal weight", b if b < 30.0 => "overweight", _ => "obesity" };
        answer(ui, cx, &format!("{b:.1}"));
        ui.label(format!("For adults, the World Health Organization calls this range “{name}”."));
        let w = |k: f64| if self.us { format!("{:.0} lb", k * m2 / 0.45359237) } else { format!("{:.0} kg", k * m2) };
        ui.label(format!("The normal range at this height is from {} to {}.", w(18.5), w(25.0)));
        ui.weak("The number says nothing about muscles, age or health. It is not meant for children, and a doctor knows more.");
    }
}

pub struct Score(Vec<(String, i64)>, i64);
impl Default for Score {
    fn default() -> Self {
        Score(vec![("Player 1".into(), 0), ("Player 2".into(), 0)], 1)
    }
}
impl Tool for Score {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let (best, n) = (self.0.iter().map(|p| p.1).max().unwrap_or(0), self.0.len());
        let mut gone = None;
        for (i, (name, x)) in self.0.iter_mut().enumerate() {
            egui::Frame::new().fill(if *x == best && best > 0 { cx.colours.select } else { cx.colours.raised }).corner_radius(8).inner_margin(10).show(ui, |ui| ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(name).desired_width(if cx.narrow { 90.0 } else { 160.0 })).named("Name");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if n > 1 && ui.button("×").on_hover_text("Remove").clicked() {
                        gone = Some(i);
                    }
                    if ui.add_sized(vec2(44.0, 38.0), egui::Button::new(RichText::new("+").size(20.0))).clicked() {
                        *x += self.1;
                    }
                    ui.add_sized(vec2(70.0, 38.0), egui::Label::new(RichText::new(x.to_string()).size(28.0).strong()));
                    if ui.add_sized(vec2(44.0, 38.0), egui::Button::new(RichText::new("−").size(20.0))).clicked() {
                        *x -= self.1;
                    }
                });
            }));
        }
        if let Some(i) = gone {
            self.0.remove(i);
        }
        ui.horizontal_wrapped(|ui| {
            if n < 8 && ui.button("One more").clicked() {
                self.0.push((format!("Player {}", n + 1), 0));
            }
            if ui.button("All to zero").clicked() {
                self.0.iter_mut().for_each(|p| p.1 = 0);
            }
            ui.add(egui::DragValue::new(&mut self.1).range(1..=1000).prefix("Steps of ")).named("Steps");
        });
    }
}

#[derive(Default)]
pub struct Tally(String);
impl Tool for Tally {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut all: Vec<(String, i64)> = cx.get("tally").and_then(|t| serde_json::from_str(t).ok()).unwrap_or_else(|| vec![("Count".into(), 0)]);
        let mut gone = None;
        for (i, (name, x)) in all.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 150.0).max(120.0);
                if hexa_ui::primary_sized(ui, &hexa_ui::TOOLS, format!("{name}: {x}"), vec2(w, 54.0)).clicked() {
                    *x += 1;
                }
                if ui.add_enabled(*x != 0, egui::Button::new("−1")).clicked() {
                    *x -= 1;
                }
                if ui.button("0").on_hover_text("Back to zero").clicked() {
                    *x = 0;
                }
                if ui.button("×").on_hover_text("Remove").clicked() {
                    gone = Some(i);
                }
            });
        }
        if let Some(i) = gone {
            all.remove(i);
        }
        ui.horizontal(|ui| {
            let e = ui.add(egui::TextEdit::singleline(&mut self.0).hint_text("Name").desired_width(160.0));
            if (ui.button("Add").clicked() || e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) && !self.0.trim().is_empty() {
                all.push((std::mem::take(&mut self.0), 0));
            }
        });
        ui.weak("The numbers are kept until you change them.");
        cx.set("tally", serde_json::to_string(&all).unwrap_or_default());
    }
}

#[derive(Default)]
pub struct Ruler {
    setup: bool,
    inch: bool,
}
impl Tool for Ruler {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        // Points for one millimetre. A bank card is 85.6 mm wide everywhere in the world.
        let mut mm: f32 = cx.get("ruler").and_then(|t| t.parse().ok()).unwrap_or(160.0f32 / 25.4).clamp(1.0, 40.0);
        choice(ui, &mut self.inch, &[(false, "Centimetres"), (true, "Inches")]);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 84.0), egui::Sense::hover());
        let p = ui.painter_at(r);
        p.rect_filled(r, 4.0, cx.colours.raised);
        let (small, mid, big) = if self.inch { (mm * 25.4 / 16.0, 8, 16) } else { (mm, 5, 10) };
        for i in 0..=(r.width() / small) as usize {
            let x = r.left() + i as f32 * small;
            let h = if i % big == 0 { 34.0 } else if i % mid == 0 { 24.0 } else { 14.0 };
            p.vline(x, r.top()..=r.top() + h, egui::Stroke::new(1.0, cx.colours.text));
            if i % big == 0 && i > 0 {
                p.text(egui::pos2(x, r.top() + 38.0), egui::Align2::CENTER_TOP, i / big, egui::FontId::proportional(15.0), cx.colours.text);
            }
        }
        if cx.get("ruler").is_none() {
            problem(ui, "It is not exact yet: the app cannot know how large your screen is.");
        }
        if ui.button("Set the size").clicked() {
            self.setup = !self.setup;
        }
        if self.setup {
            ui.label("Hold a bank card against the screen, and move the slider until the box is as wide as the card.");
            ui.spacing_mut().slider_width = (ui.available_width() - 20.0).min(500.0);
            if ui.add(egui::Slider::new(&mut mm, 1.5..=14.0).show_value(false).text("size")).changed() {
                cx.set("ruler", mm.to_string());
            }
            let (r, _) = ui.allocate_exact_size(vec2(mm * 85.6, mm * 53.98), egui::Sense::hover());
            ui.painter().rect_filled(r, mm * 3.2, cx.colours.accent);
        }
    }
}

#[derive(Default)]
pub struct Screen(Option<usize>);
const TESTS: [(&str, Color32); 6] = [("White", Color32::WHITE), ("Black", Color32::BLACK), ("Red", Color32::from_rgb(255, 0, 0)), ("Green", Color32::from_rgb(0, 255, 0)), ("Blue", Color32::from_rgb(0, 0, 255)), ("Grey", Color32::from_rgb(128, 128, 128))];
impl Tool for Screen {
    fn show(&mut self, ui: &mut Ui, _: &mut Cx) {
        ui.label("Fills the whole screen with one colour. Look for dots in another colour. White is also a lamp.");
        ui.horizontal_wrapped(|ui| for (i, (t, _)) in TESTS.iter().enumerate() {
            if ui.button(*t).clicked() {
                self.0 = Some(i);
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
            }
        });
        let Some(i) = self.0 else { return };
        let ctx = ui.ctx().clone();
        egui::Area::new(egui::Id::unique("screen-test")).order(egui::Order::Foreground).fixed_pos(egui::Pos2::ZERO).constrain(false).show(&ctx, |ui| {
            let all = ctx.viewport_rect();
            let r = ui.allocate_rect(all, egui::Sense::click());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Next colour"));
            ui.painter().rect_filled(all, 0.0, TESTS[i].1);
            if ctx.input(|i| i.pointer.time_since_last_movement()) < 2.0 {
                ui.painter().text(all.center_bottom() - vec2(0.0, 24.0), egui::Align2::CENTER_BOTTOM, "Click for the next colour, Escape to stop", egui::FontId::proportional(14.0), if i == 0 || i == 3 { Color32::BLACK } else { Color32::WHITE });
                ctx.request_repaint_after_secs(0.5);
            }
            if r.clicked() {
                self.0 = Some((i + 1) % TESTS.len());
            }
        });
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.0 = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
    }
    fn running(&self) -> bool {
        self.0.is_some()
    }
}

#[cfg(test)]
#[test]
fn recipes() {
    for (l, k, want) in [("250 g flour", 1.5, "375 g flour"), ("1/2 l milk", 1.5, "3/4 l milk"), ("3 eggs", 1.5, "4 1/2 eggs"), ("1 1/2 spoons", 2.0, "3 spoons"), ("salt", 3.0, "salt"), ("2-3 apples", 2.0, "4-6 apples"), ("1,5 kg", 2.0, "3 kg"), ("about 100 ml", 0.5, "about 50 ml"), ("2 cans (400 g)", 2.0, "4 cans (400 g)"), ("½ lemon", 2.0, "1 lemon")] {
        assert_eq!(scale(l, k), want);
    }
}
