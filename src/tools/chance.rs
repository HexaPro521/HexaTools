use super::*;
use crate::logic::chance;

pub struct Dice {
    count: u32,
    sides: u32,
    rolled: Vec<u32>,
    past: Vec<u32>,
}
impl Default for Dice {
    fn default() -> Self {
        Dice { count: 2, sides: 6, rolled: vec![], past: vec![] }
    }
}
fn die(ui: &mut Ui, cx: &Cx, n: u32, dots: bool) {
    let (r, resp) = ui.allocate_exact_size(vec2(58.0, 58.0), egui::Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, n.to_string()));
    ui.painter().rect_filled(r, 10.0, cx.colours.raised);
    ui.painter().rect_stroke(r, 10.0, egui::Stroke::new(1.0, cx.colours.line), egui::StrokeKind::Inside);
    if !dots {
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, n, egui::FontId::proportional(24.0), cx.colours.text);
        return;
    }
    let dot = |x: f32, y: f32| _ = ui.painter().circle_filled(r.center() + vec2(x, y) * 15.0, 4.8, cx.colours.text);
    if n % 2 == 1 { dot(0.0, 0.0) }
    if n > 1 { dot(-1.0, -1.0); dot(1.0, 1.0) }
    if n > 3 { dot(1.0, -1.0); dot(-1.0, 1.0) }
    if n == 6 { dot(-1.0, 0.0); dot(1.0, 0.0) }
}
impl Tool for Dice {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.add(egui::Slider::new(&mut self.count, 1..=20).text("dice"));
        choice(ui, &mut self.sides, &[(4, "4 sides"), (6, "6"), (8, "8"), (10, "10"), (12, "12"), (20, "20"), (100, "100")]);
        if hexa_ui::primary_sized(ui, &hexa_ui::TOOLS, "Roll", vec2(140.0, 40.0)).clicked() {
            self.rolled = chance::dice(self.count, self.sides);
            self.past.insert(0, self.rolled.iter().sum());
            self.past.truncate(20);
        }
        if self.rolled.is_empty() {
            return;
        }
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| self.rolled.iter().for_each(|n| die(ui, cx, *n, self.sides == 6)));
        answer(ui, cx, &self.rolled.iter().sum::<u32>().to_string());
        ui.weak(format!("Before: {}", self.past.iter().skip(1).map(u32::to_string).collect::<Vec<_>>().join(", ")));
    }
}

#[derive(Default)]
pub struct Coin {
    side: Option<bool>,
    seen: [u32; 2],
}
impl Tool for Coin {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if hexa_ui::primary_sized(ui, &hexa_ui::TOOLS, "Flip", vec2(140.0, 40.0)).clicked() {
            let heads = chance::below(2) == 0;
            self.side = Some(heads);
            self.seen[!heads as usize] += 1;
        }
        if let Some(s) = self.side {
            answer(ui, cx, if s { "Heads" } else { "Tails" });
            ui.weak(format!("Heads {}, tails {}", self.seen[0], self.seen[1]));
        }
    }
}

pub struct Numbers {
    low: i64,
    high: i64,
    many: usize,
    unique: bool,
    sorted: bool,
    out: Vec<i64>,
}
impl Default for Numbers {
    fn default() -> Self {
        Numbers { low: 1, high: 49, many: 6, unique: true, sorted: true, out: vec![] }
    }
}
impl Tool for Numbers {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal_wrapped(|ui| {
            ui.label("From");
            ui.add(egui::DragValue::new(&mut self.low).range(-1_000_000_000..=1_000_000_000)).named("From");
            ui.label("to");
            ui.add(egui::DragValue::new(&mut self.high).range(-1_000_000_000..=1_000_000_000)).named("To");
        });
        ui.add(egui::Slider::new(&mut self.many, 1..=100).text("numbers"));
        ui.checkbox(&mut self.unique, "None twice");
        ui.checkbox(&mut self.sorted, "In order");
        let (a, b) = (self.low.min(self.high), self.low.max(self.high));
        let span = (b - a + 1) as u64;
        if self.unique && self.many as u64 > span {
            return problem(ui, &format!("There are only {span} different numbers"));
        }
        if main_button(ui, "Draw") {
            self.out.clear();
            while self.out.len() < self.many {
                let n = a + chance::below(span) as i64;
                if !self.unique || !self.out.contains(&n) {
                    self.out.push(n);
                }
            }
            if self.sorted {
                self.out.sort();
            }
        }
        if !self.out.is_empty() {
            answer(ui, cx, &self.out.iter().map(i64::to_string).collect::<Vec<_>>().join("  "));
        }
    }
}

fn names(t: &str) -> Vec<String> {
    t.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

#[derive(Default)]
pub struct Pick {
    text: String,
    out: Option<String>,
    gone: bool,
}
impl Tool for Pick {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        area(ui, "names", &mut self.text, "One name or thing on each line", 10);
        ui.checkbox(&mut self.gone, "Take it off the list afterwards");
        let all = names(&self.text);
        ui.add_enabled_ui(!all.is_empty(), |ui| {
            if main_button(ui, "Pick one") {
                let i = chance::below(all.len() as u64) as usize;
                self.out = Some(all[i].clone());
                if self.gone {
                    self.text = all.iter().enumerate().filter(|x| x.0 != i).map(|x| x.1.as_str()).collect::<Vec<_>>().join("\n");
                }
            }
        });
        if let Some(t) = &self.out {
            answer(ui, cx, t);
        }
    }
}

pub struct Teams {
    text: String,
    teams: usize,
    out: Vec<Vec<String>>,
}
impl Default for Teams {
    fn default() -> Self {
        Teams { text: String::new(), teams: 2, out: vec![] }
    }
}
impl Tool for Teams {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        area(ui, "names", &mut self.text, "One name on each line", 10);
        ui.add(egui::Slider::new(&mut self.teams, 2..=12).text("teams"));
        let all = names(&self.text);
        ui.add_enabled_ui(all.len() >= 2, |ui| {
            if main_button(ui, "Make teams") {
                self.out = chance::teams(&all, self.teams);
            }
        });
        for (i, t) in self.out.iter().enumerate() {
            egui::Frame::new().fill(cx.colours.raised).corner_radius(8).inner_margin(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.strong(format!("Team {}", i + 1));
                ui.label(t.join(", "));
            });
        }
        if !self.out.is_empty() && ui.button("Copy").clicked() {
            cx.copy(ui.ctx(), self.out.iter().enumerate().map(|(i, t)| format!("Team {}: {}", i + 1, t.join(", "))).collect::<Vec<_>>().join("\n"));
        }
    }
}
