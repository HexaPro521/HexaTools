use super::*;
use crate::logic::{calc, codes, money, show, units};

#[derive(Default)]
pub struct Calculator {
    text: String,
    radians: bool,
    /// What was asked and what came out, the newest last.
    past: Vec<(String, f64)>,
    names: Vec<(String, f64)>,
    started: bool,
}
const KEYS: [[&str; 5]; 6] = [["(", ")", "%", "⌫", "C"], ["7", "8", "9", "÷", "√"], ["4", "5", "6", "×", "^"], ["1", "2", "3", "−", "π"], ["0", ".", "ans", "+", "="], ["sin", "cos", "tan", "ln", "log"]];
impl Calculator {
    fn work(&self) -> Option<Result<f64, String>> {
        (!self.text.trim().is_empty()).then(|| calc::line(&self.text, !self.radians, self.last(), &mut self.names.clone()))
    }
    fn last(&self) -> f64 {
        self.past.last().map_or(0.0, |p| p.1)
    }
    fn enter(&mut self) {
        if let Some(Ok(x)) = self.work() {
            let _ = calc::line(&self.text, !self.radians, self.last(), &mut self.names);
            self.past.push((std::mem::take(&mut self.text), x));
            if self.past.len() > 100 {
                self.past.remove(0);
            }
        }
    }
}
impl Tool for Calculator {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        egui::ScrollArea::vertical().id_salt("past").max_height(if cx.narrow { 130.0 } else { 170.0 }).stick_to_bottom(true).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut again = None;
            for (t, x) in &self.past {
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new(t).color(cx.colours.dim)).frame(false)).on_hover_text("Use it again").clicked() {
                        again = Some(t.clone());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new(show(*x)).monospace()).frame(false)).on_hover_text("Copy").clicked() {
                            cx.copy(ui.ctx(), show(*x));
                        }
                    });
                });
            }
            if let Some(t) = again {
                self.text = t;
            }
        });
        let now = self.work();
        let e = ui.add(egui::TextEdit::singleline(&mut self.text).font(egui::FontId::monospace(22.0)).hint_text("2(3+4)^2").desired_width(f32::INFINITY));
        let e = e.on_hover_text("Also: sqrt, sin, ln, 5!, 17 mod 5, 200+10%, ans, and names such as rate = 1.2");
        if !self.started && !hexa_ui::touched(ui.ctx()) {
            e.request_focus();
        }
        self.started = true;
        if e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.enter();
            e.request_focus();
        }
        match now {
            Some(Ok(x)) => answer(ui, cx, &show(x)),
            Some(Err(e)) => {
                ui.add_space(6.0);
                egui::Frame::new().fill(cx.colours.raised).corner_radius(8).inner_margin(12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add_sized(vec2(ui.available_width(), 30.0), egui::Label::new(RichText::new(e).color(cx.colours.dim)));
                });
                ui.add_space(6.0);
            }
            None => answer(ui, cx, &show(self.last())),
        }
        let w = (ui.available_width() - 4.0 * 6.0) / 5.0;
        let h = if cx.narrow { 46.0 } else { 36.0 };
        for r in KEYS {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for k in r {
                    let hit = if k == "=" { hexa_ui::primary_sized(ui, &hexa_ui::TOOLS, k, vec2(w, h)).clicked() } else { ui.add_sized(vec2(w, h), egui::Button::new(RichText::new(k).size(16.0))).clicked() };
                    if hit {
                        match k {
                            "C" => self.text.clear(),
                            "⌫" => _ = self.text.pop(),
                            "=" => self.enter(),
                            _ => {
                                self.text += k;
                                if k.len() == 3 && k.is_ascii() && k != "ans" || k == "ln" {
                                    self.text.push('(');
                                }
                            }
                        }
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.radians, "Angles in radians");
            if !self.past.is_empty() && ui.button("Clear the history").clicked() {
                self.past.clear();
            }
        });
        if !self.names.is_empty() {
            ui.weak(self.names.iter().map(|(n, x)| format!("{n} = {}", show(*x))).collect::<Vec<_>>().join(",  "));
        }
    }
}

pub struct Units {
    group: usize,
    from: usize,
    to: usize,
    text: String,
}
impl Default for Units {
    fn default() -> Self {
        Units { group: 0, from: 1, to: 9, text: "1".into() }
    }
}
impl Tool for Units {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal_wrapped(|ui| {
            for (i, g) in units::GROUPS.iter().enumerate() {
                if ui.selectable_label(self.group == i, g.name).clicked() {
                    (self.group, self.from, self.to) = (i, 0, 1);
                }
            }
        });
        ui.separator();
        let g = &units::GROUPS[self.group];
        let pick = |ui: &mut Ui, id: &str, at: &mut usize| {
            egui::ComboBox::from_id_salt(id).selected_text(g.units[*at].0).width(190.0).height(360.0).show_ui(ui, |ui| g.units.iter().enumerate().for_each(|(i, u)| _ = ui.selectable_value(at, i, u.0))).response.named(id);
        };
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.text).desired_width(130.0)).named("Amount");
            pick(ui, "from", &mut self.from);
            if ui.button("Swap").clicked() {
                std::mem::swap(&mut self.from, &mut self.to);
            }
            pick(ui, "to", &mut self.to);
        });
        match crate::logic::number(&self.text) {
            Some(x) => {
                answer(ui, cx, &format!("{} {}", show(units::convert(g, x, self.from, self.to)), g.units[self.to].0));
                ui.weak("The same in all of them");
                for (i, u) in g.units.iter().enumerate().filter(|u| u.0 != self.from) {
                    row(ui, cx, u.0, &show(units::convert(g, x, self.from, i)));
                }
            }
            None => problem(ui, "This is not a number"),
        }
    }
}

pub struct Percent {
    f: [String; 8],
}
impl Default for Percent {
    fn default() -> Self {
        Percent { f: ["15", "80", "12", "80", "80", "100", "80", "20"].map(String::from) }
    }
}
impl Tool for Percent {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut line = |ui: &mut Ui, i: usize, words: [&str; 3], f: &dyn Fn(f64, f64) -> String| {
            ui.horizontal_wrapped(|ui| {
                let mut field = |ui: &mut Ui, k: usize| {
                    ui.add(egui::TextEdit::singleline(&mut self.f[k]).desired_width(70.0)).named(if words[k - i].is_empty() { "Number" } else { words[k - i] });
                    crate::logic::number(&self.f[k])
                };
                ui.label(words[0]);
                let a = field(ui, i);
                ui.label(words[1]);
                let b = field(ui, i + 1);
                ui.label(words[2]);
                let t = a.zip(b).map_or("?".into(), |(a, b)| f(a, b));
                ui.label(RichText::new(&t).size(18.0).strong());
                if ui.button("Copy").clicked() {
                    cx.copy(ui.ctx(), t);
                }
            });
            ui.separator();
        };
        line(ui, 0, ["", "% of", "is"], &|a, b| show(a * b / 100.0));
        line(ui, 2, ["", "is, out of", ","], &|a, b| if b == 0.0 { "?".into() } else { format!("{} %", show(a / b * 100.0)) });
        line(ui, 4, ["From", "to", "is a change of"], &|a, b| if a == 0.0 { "?".into() } else { format!("{}{} %", if b > a { "+" } else { "" }, show((b - a) / a.abs() * 100.0)) });
        line(ui, 6, ["", "with this % more or less:", "gives"], &|a, b| format!("{} or {}", show(a * (1.0 + b / 100.0)), show(a * (1.0 - b / 100.0))));
    }
}

pub struct Tip {
    bill: String,
    tip: f64,
    people: u32,
    round: bool,
}
impl Default for Tip {
    fn default() -> Self {
        Tip { bill: "84.50".into(), tip: 15.0, people: 2, round: false }
    }
}
impl Tool for Tip {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let bill = number(ui, "Bill", &mut self.bill, "");
        ui.add(egui::Slider::new(&mut self.tip, 0.0..=30.0).step_by(0.5).suffix(" %").text("tip"));
        ui.add(egui::Slider::new(&mut self.people, 1..=20).text("people"));
        ui.checkbox(&mut self.round, "Everybody pays a whole amount");
        if let Some(b) = bill {
            let mut each = b * (1.0 + self.tip / 100.0) / self.people as f64;
            if self.round {
                each = each.ceil();
            }
            let all = each * self.people as f64;
            answer(ui, cx, &format!("{} each", money(each)));
            row(ui, cx, "In all", &money(all));
            row(ui, cx, "Tip", &money(all - b));
        }
    }
}

pub struct Loan {
    sum: String,
    rate: String,
    years: String,
}
impl Default for Loan {
    fn default() -> Self {
        Loan { sum: "20000".into(), rate: "5".into(), years: "5".into() }
    }
}
pub fn monthly(sum: f64, rate: f64, months: f64) -> f64 {
    let r = rate / 1200.0;
    if r == 0.0 { sum / months } else { sum * r / (1.0 - (1.0 + r).powf(-months)) }
}
impl Tool for Loan {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let (s, r, y) = (number(ui, "Loan", &mut self.sum, ""), number(ui, "Interest in a year", &mut self.rate, "%"), number(ui, "Paid back in", &mut self.years, "years"));
        let (Some(s), Some(r), Some(y)) = (s, r, y) else { return };
        let n = (y * 12.0).round();
        if !(1.0..=1200.0).contains(&n) || !(0.0..=1000.0).contains(&r) || s <= 0.0 {
            return problem(ui, "These numbers do not make a loan");
        }
        let m = monthly(s, r, n);
        answer(ui, cx, &format!("{} a month", money(m)));
        row(ui, cx, "Paid in all", &money(m * n));
        row(ui, cx, "Interest", &money(m * n - s));
        ui.add_space(8.0);
        ui.strong("What is still owed");
        let mut left = s;
        egui::Grid::new("owed").striped(true).num_columns(3).spacing(vec2(28.0, 4.0)).show(ui, |ui| {
            ["Year", "Interest", "Left"].iter().for_each(|t| _ = ui.weak(*t));
            ui.end_row();
            for year in 1..=(n / 12.0).ceil() as u32 {
                let mut paid = 0.0;
                for _ in 0..12.min(n as u32 - (year - 1) * 12) {
                    let i = left * r / 1200.0;
                    paid += i;
                    left -= m - i;
                }
                ui.label(year.to_string());
                ui.label(money(paid));
                ui.label(money(left.max(0.0)));
                ui.end_row();
            }
        });
        ui.weak("Real loans can have fees and other rules. This is only the calculation.");
    }
}

pub struct Savings {
    start: String,
    month: String,
    rate: String,
    years: String,
}
impl Default for Savings {
    fn default() -> Self {
        Savings { start: "1000".into(), month: "100".into(), rate: "3".into(), years: "10".into() }
    }
}
impl Tool for Savings {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let f = (number(ui, "At the start", &mut self.start, ""), number(ui, "Added each month", &mut self.month, ""), number(ui, "Interest in a year", &mut self.rate, "%"), number(ui, "For", &mut self.years, "years"));
        let (Some(s), Some(m), Some(r), Some(y)) = f else { return };
        if !(0.0..=200.0).contains(&y) || !(-100.0..=1000.0).contains(&r) {
            return problem(ui, "These numbers are out of range");
        }
        let n = (y * 12.0).round() as u32;
        // A year brings exactly the interest of a year.
        let g = (1.0 + r / 100.0).powf(1.0 / 12.0);
        let end = (0..n).fold(s, |x, _| x * g + m);
        let put = s + m * n as f64;
        answer(ui, cx, &money(end));
        row(ui, cx, "Put in", &money(put));
        row(ui, cx, "Interest", &money(end - put));
    }
}

pub struct Bases {
    text: String,
    base: u32,
}
impl Default for Bases {
    fn default() -> Self {
        Bases { text: "2026".into(), base: 10 }
    }
}
impl Tool for Bases {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        choice(ui, &mut self.base, &[(10, "Decimal"), (2, "Binary"), (16, "Hexadecimal"), (8, "Octal"), (36, "Base 36"), (0, "Roman")]);
        ui.add(egui::TextEdit::singleline(&mut self.text).font(egui::FontId::monospace(18.0)).desired_width(f32::INFINITY)).named("Number");
        let n = if self.base == 0 { codes::from_roman(&self.text).map(u128::from) } else { codes::from_base(&self.text, self.base) };
        let Some(n) = n else { return problem(ui, "This is not a whole number of that kind") };
        for (name, b) in [("Decimal", 10), ("Binary", 2), ("Hexadecimal", 16), ("Octal", 8), ("Base 36", 36)] {
            row(ui, cx, name, &codes::in_base(n, b));
        }
        if let Some(r) = u32::try_from(n).ok().and_then(codes::roman) {
            row(ui, cx, "Roman", &r);
        }
    }
}

#[cfg(test)]
#[test]
fn a_loan() {
    assert!((monthly(20000.0, 5.0, 60.0) - 377.42).abs() < 0.01 && monthly(1200.0, 0.0, 12.0) == 100.0);
}
