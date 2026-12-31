use super::*;
use crate::logic::dates::{self, span};
use crate::sound;
use chrono::{Datelike, NaiveDate};

/// A date that can be typed or chosen in a small calendar.
pub(super) fn date(ui: &mut Ui, label: &str, d: &mut NaiveDate) {
    ui.horizontal(|ui| {
        side(ui, 90.0, label.into());
        let (mut y, mut m, mut day) = (d.year(), d.month(), d.day());
        let mut hit = ui.add(egui::DragValue::new(&mut day).range(1..=31)).named("Day").changed();
        egui::ComboBox::from_id_salt((label, "month")).selected_text(d.format("%B").to_string()).width(100.0).height(400.0).show_ui(ui, |ui| {
            for i in 1..=12 {
                let name = NaiveDate::from_ymd_opt(2000, i, 1).map(|x| x.format("%B").to_string()).unwrap_or_default();
                hit |= ui.selectable_value(&mut m, i, name).changed();
            }
        }).response.named("Month");
        hit |= ui.add(egui::DragValue::new(&mut y).range(1..=9999)).named("Year").changed();
        if hit {
            // The 31st of a short month is its last day.
            *d = (28..=day).rev().chain([day]).find_map(|x| NaiveDate::from_ymd_opt(y, m, x)).unwrap_or(*d);
        }
        if ui.button("Today").clicked() {
            *d = dates::today();
        }
    });
    ui.horizontal(|ui| {
        ui.add_space(96.0);
        ui.weak(dates::long(*d));
    });
}

#[derive(Default)]
pub struct Stopwatch {
    /// Time from earlier runs, and when this one started.
    before: f64,
    since: Option<f64>,
    rounds: Vec<f64>,
}
impl Stopwatch {
    fn time(&self, now: f64) -> f64 {
        self.before + self.since.map_or(0.0, |s| now - s)
    }
}
fn fine(t: f64) -> String {
    format!("{}.{:02}", span(t), (t.max(0.0) * 100.0) as u64 % 100)
}
impl Tool for Stopwatch {
    fn running(&self) -> bool {
        self.since.is_some()
    }
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = self.time(cx.now);
        huge(ui, &fine(t));
        ui.horizontal(|ui| {
            if main_button(ui, if self.since.is_some() { "Stop" } else if t > 0.0 { "Go on" } else { "Start" }) {
                (self.before, self.since) = if self.since.is_some() { (t, None) } else { (t, Some(cx.now)) };
            }
            if ui.add_enabled(self.since.is_some(), egui::Button::new("Round")).clicked() {
                self.rounds.push(t);
            }
            if ui.add_enabled(t > 0.0, egui::Button::new("Back to zero")).clicked() {
                *self = Self::default();
            }
            if !self.rounds.is_empty() && ui.button("Copy the rounds").clicked() {
                let all = self.rounds.iter().enumerate().map(|(i, r)| format!("{}\t{}\t{}", i + 1, fine(r - if i > 0 { self.rounds[i - 1] } else { 0.0 }), fine(*r))).collect::<Vec<_>>();
                cx.copy(ui.ctx(), all.join("\n"));
            }
        });
        if self.since.is_some() {
            ui.ctx().request_repaint();
        }
        let long = |i: usize| self.rounds[i] - if i > 0 { self.rounds[i - 1] } else { 0.0 };
        let best = (0..self.rounds.len()).min_by(|a, b| long(*a).total_cmp(&long(*b)));
        ui.add_space(8.0);
        egui::Grid::new("rounds").striped(true).spacing(vec2(28.0, 5.0)).show(ui, |ui| {
            for i in (0..self.rounds.len()).rev() {
                ui.label(format!("{}", i + 1));
                ui.monospace(fine(long(i)));
                ui.weak(RichText::new(fine(self.rounds[i])).monospace());
                ui.label(if Some(i) == best && self.rounds.len() > 1 { "fastest" } else { "" });
                ui.end_row();
            }
        });
    }
}

struct Timer {
    id: u64,
    name: String,
    long: f64,
    /// When it ends, or how much is left while it stands still.
    end: Option<f64>,
    left: f64,
    rung: bool,
}
pub struct Timers {
    list: Vec<Timer>,
    next: u64,
    h: u32,
    m: u32,
    s: u32,
    name: String,
}
impl Default for Timers {
    fn default() -> Self {
        Timers { list: vec![], next: 1, h: 0, m: 5, s: 0, name: String::new() }
    }
}
fn ring(id: u64, after: Option<f64>) -> bool {
    sound::set(|s| {
        s.bells.retain(|b| b.0 != id);
        if let Some(a) = after {
            s.bells.push((id, a.max(0.0)));
        }
    })
}
impl Timers {
    fn add(&mut self, long: f64, name: String, cx: &mut Cx) {
        if long <= 0.0 {
            return;
        }
        let id = self.next;
        self.next += 1;
        self.list.push(Timer { id, name, long, end: Some(cx.now + long), left: long, rung: false });
        if !ring(id, Some(long)) {
            cx.say("There is no speaker: watch the screen instead");
        }
    }
}
impl Tool for Timers {
    fn running(&self) -> bool {
        self.list.iter().any(|t| t.end.is_some())
    }
    fn tick(&mut self, ctx: &egui::Context, cx: &mut Cx) {
        for t in &mut self.list {
            let Some(end) = t.end else { continue };
            if cx.now < end {
                ctx.request_repaint_after_secs((end - cx.now).min(1.0) as f32);
            } else if !t.rung {
                t.rung = true;
                cx.toast = Some((if t.name.is_empty() { format!("The timer for {} is done", span(t.long)) } else { format!("{} is done", t.name) }, cx.now + 60.0));
                ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Critical));
            }
        }
    }
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal_wrapped(|ui| {
            for m in [1, 3, 5, 10, 15, 20, 30, 45, 60] {
                if ui.button(format!("{m} min")).clicked() {
                    self.add(m as f64 * 60.0, String::new(), cx);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::DragValue::new(&mut self.h).range(0..=99).suffix(" h")).named("Hours");
            ui.add(egui::DragValue::new(&mut self.m).range(0..=59).suffix(" min")).named("Minutes");
            ui.add(egui::DragValue::new(&mut self.s).range(0..=59).suffix(" s")).named("Seconds");
            ui.add(egui::TextEdit::singleline(&mut self.name).hint_text("Name, if you like").desired_width(140.0));
            if main_button(ui, "Start") {
                let long = (self.h * 3600 + self.m * 60 + self.s) as f64;
                let name = std::mem::take(&mut self.name);
                self.add(long, name, cx);
            }
        });
        ui.separator();
        let mut gone = None;
        for (i, t) in self.list.iter_mut().enumerate() {
            let left = t.end.map_or(t.left, |e| e - cx.now);
            let done = left <= 0.0;
            egui::Frame::new().fill(if done { cx.colours.select } else { cx.colours.raised }).corner_radius(8).inner_margin(10).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if done { "Done".into() } else { span(left.ceil()) }).size(28.0).monospace());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(if done { "OK" } else { "Remove" }).clicked() {
                            ring(t.id, None);
                            gone = Some(i);
                        }
                        if done && ui.button("Again").clicked() {
                            (t.end, t.rung) = (Some(cx.now + t.long), false);
                            ring(t.id, Some(t.long));
                        }
                        if !done && ui.button(if t.end.is_some() { "Pause" } else { "Go on" }).clicked() {
                            if t.end.take().is_some() {
                                t.left = left;
                                ring(t.id, None);
                            } else {
                                t.end = Some(cx.now + t.left);
                                ring(t.id, Some(t.left));
                            }
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(if t.name.is_empty() { span(t.long) } else { t.name.clone() }).truncate()));
                    });
                });
                ui.add(egui::ProgressBar::new((1.0 - left / t.long).clamp(0.0, 1.0) as f32).desired_height(4.0));
            });
        }
        if let Some(i) = gone {
            self.list.remove(i);
            cx.toast = None;
        }
        if self.list.is_empty() {
            ui.weak("They go on while you use other tools, as long as HexaTools is open.");
        }
    }
}

pub struct Focus {
    work: u32,
    rest: u32,
    /// Whether it is time to work, when it ends, and how many were done.
    now: Option<(bool, f64)>,
    done: u32,
}
impl Default for Focus {
    fn default() -> Self {
        Focus { work: 25, rest: 5, now: None, done: 0 }
    }
}
const FOCUS: u64 = u64::MAX;
impl Tool for Focus {
    fn running(&self) -> bool {
        self.now.is_some()
    }
    fn tick(&mut self, ctx: &egui::Context, cx: &mut Cx) {
        let Some((work, end)) = self.now else { return };
        if cx.now >= end {
            self.done += work as u32;
            let next = if work { self.rest } else { self.work } as f64 * 60.0;
            self.now = Some((!work, cx.now + next));
            cx.toast = Some((if work { "Time for a break" } else { "Back to work" }.into(), cx.now + 20.0));
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational));
            // Rings for four seconds and then waits for the next change.
            sound::set(|s| s.bells.retain(|b| b.0 != FOCUS || b.1 > -4.0));
            ring(FOCUS - 1 - self.done as u64 % 2, Some(next));
        } else {
            ctx.request_repaint_after_secs((end - cx.now).min(1.0) as f32);
            sound::set(|s| s.bells.retain(|b| b.0 < FOCUS - 9 || b.1 > -4.0));
        }
    }
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        match self.now {
            Some((work, end)) => {
                ui.vertical_centered(|ui| ui.heading(if work { "Work" } else { "Break" }));
                huge(ui, &span((end - cx.now).ceil()));
            }
            None => huge(ui, &span(self.work as f64 * 60.0)),
        }
        ui.horizontal(|ui| {
            if self.now.is_none() {
                if main_button(ui, "Start") {
                    self.now = Some((true, cx.now + self.work as f64 * 60.0));
                    ring(FOCUS - 1, Some(self.work as f64 * 60.0));
                }
            } else {
                if ui.button("Skip").clicked() {
                    sound::set(|s| s.bells.retain(|b| b.0 < FOCUS - 9));
                    if let Some(n) = &mut self.now {
                        n.1 = cx.now;
                    }
                }
                if ui.button("Stop").clicked() {
                    self.now = None;
                    sound::set(|s| s.bells.retain(|b| b.0 < FOCUS - 9));
                }
            }
            ui.weak(format!("Done today: {}", self.done));
        });
        ui.add_enabled_ui(self.now.is_none(), |ui| {
            ui.add(egui::Slider::new(&mut self.work, 5..=90).text("minutes of work"));
            ui.add(egui::Slider::new(&mut self.rest, 1..=30).text("minutes of break"));
        });
    }
}

#[derive(Default)]
pub struct Clocks {
    add: String,
}
impl Tool for Clocks {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut mine: Vec<String> = cx.get("clocks").unwrap_or("New York|London|Paris|Tokyo").split('|').filter(|c| !c.is_empty()).map(String::from).collect();
        let at = chrono::Utc::now();
        ui.ctx().request_repaint_after_secs(1.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(chrono::Local::now().format("%H:%M:%S").to_string()).size(34.0).monospace());
            ui.weak(format!("here, {}", dates::long(dates::today())));
        });
        ui.separator();
        let (mut gone, mut up) = (None, None);
        for (i, c) in mine.iter().enumerate() {
            let zone = dates::CITIES.iter().find(|x| x.0 == c).map_or(c.as_str(), |x| x.1);
            let Some(k) = dates::clock(zone, at) else { continue };
            egui::Frame::new().fill(if k.night { cx.colours.bg } else { cx.colours.raised }).corner_radius(8).inner_margin(10).show(ui, |ui| ui.horizontal(|ui| {
                ui.label(RichText::new(&k.time[..5]).size(26.0).monospace());
                ui.vertical(|ui| {
                    ui.strong(c.rsplit('/').next().unwrap_or(c).replace('_', " "));
                    let h = crate::logic::show(k.ahead.abs());
                    ui.weak(format!("{}, {}", k.day, if k.ahead == 0.0 { "same time".into() } else { format!("{h} h {}", if k.ahead > 0.0 { "ahead" } else { "behind" }) }));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("×").on_hover_text("Remove").clicked() {
                        gone = Some(i);
                    }
                    if i > 0 && ui.button("↑").on_hover_text("Move up").clicked() {
                        up = Some(i);
                    }
                });
            }));
        }
        if let Some(i) = gone {
            mine.remove(i);
        }
        if let Some(i) = up {
            mine.swap(i, i - 1);
        }
        ui.add_space(6.0);
        ui.add(egui::TextEdit::singleline(&mut self.add).hint_text("Add a city or time zone"));
        if !self.add.trim().is_empty() {
            let t = self.add.trim().to_lowercase();
            let zones = chrono_tz::TZ_VARIANTS.iter().map(|z| z.name()).filter(|z| z.to_lowercase().replace('_', " ").contains(&t));
            let all: Vec<&str> = dates::CITIES.iter().map(|c| c.0).filter(|c| c.to_lowercase().contains(&t)).chain(zones).filter(|c| !mine.iter().any(|m| m == c)).take(12).collect();
            ui.horizontal_wrapped(|ui| for c in &all {
                if ui.button(*c).clicked() {
                    mine.push(c.to_string());
                    self.add.clear();
                }
            });
            if all.is_empty() {
                ui.weak("No city or zone has this name. Try a large city nearby.");
            }
        }
        // Even with none left, the four from the start do not come back.
        let t = if mine.is_empty() { "|".into() } else { mine.join("|") };
        if cx.get("clocks").is_some() || t != "New York|London|Paris|Tokyo" {
            cx.set("clocks", t);
        }
    }
}

pub struct Between {
    a: NaiveDate,
    b: NaiveDate,
}
impl Default for Between {
    fn default() -> Self {
        let t = dates::today();
        Between { a: t, b: NaiveDate::from_ymd_opt(t.year(), 12, 25).filter(|d| *d > t).or_else(|| NaiveDate::from_ymd_opt(t.year() + 1, 12, 25)).unwrap_or(t) }
    }
}
fn many(n: impl Into<i64>, one: &str) -> String {
    let n = n.into();
    format!("{n} {one}{}", if n.abs() == 1 { "" } else { "s" })
}
impl Tool for Between {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        date(ui, "From", &mut self.a);
        date(ui, "To", &mut self.b);
        let n = (self.b - self.a).num_days();
        answer(ui, cx, &many(n, "day"));
        let (y, m, d) = dates::apart(self.a, self.b);
        row(ui, cx, "Or", &[(y, "year"), (m, "month"), (d, "day")].iter().filter(|x| x.0 > 0).map(|x| many(x.0, x.1)).collect::<Vec<_>>().join(", "));
        row(ui, cx, "In weeks", &format!("{}, {}", many(n.abs() / 7, "week"), many(n.abs() % 7, "day")));
        row(ui, cx, "Monday–Friday", &format!("{}, first and last included", many(dates::working_days(self.a, self.b), "day")));
    }
}

pub struct AddDays {
    from: NaiveDate,
    n: i64,
    unit: u8,
}
impl Default for AddDays {
    fn default() -> Self {
        AddDays { from: dates::today(), n: 30, unit: 0 }
    }
}
impl Tool for AddDays {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        date(ui, "From", &mut self.from);
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.n).range(-100_000..=100_000)).named("How many");
            choice(ui, &mut self.unit, &[(0, "days"), (1, "weeks"), (2, "months"), (3, "years")]);
        });
        ui.weak("A minus goes back in time.");
        let d = match self.unit {
            0 => dates::add(self.from, self.n, 0),
            1 => dates::add(self.from, self.n * 7, 0),
            2 => dates::add(self.from, 0, self.n as i32),
            _ => dates::add(self.from, 0, self.n as i32 * 12),
        };
        match d {
            Some(d) => {
                answer(ui, cx, &dates::long(d));
                row(ui, cx, "Short", &d.to_string());
                row(ui, cx, "Week", &dates::week(d).to_string());
            }
            None => problem(ui, "That is too far away"),
        }
    }
}

pub struct Age(NaiveDate);
impl Default for Age {
    fn default() -> Self {
        Age(NaiveDate::from_ymd_opt(2000, 1, 1).unwrap_or_default())
    }
}
impl Tool for Age {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        date(ui, "Born", &mut self.0);
        let t = dates::today();
        if self.0 > t {
            return problem(ui, "This day is still to come");
        }
        let (y, m, d) = dates::apart(self.0, t);
        answer(ui, cx, &many(y, "year"));
        row(ui, cx, "Exactly", &format!("{}, {}, {}", many(y, "year"), many(m, "month"), many(d, "day")));
        row(ui, cx, "In days", &(t - self.0).num_days().to_string());
        if let Some((d, n)) = dates::birthday(self.0, t) {
            row(ui, cx, "Next birthday", &if d == t { format!("today: {n}!") } else { format!("{}: {n}, in {}", dates::long(d), many((d - t).num_days(), "day")) });
        }
    }
}

#[derive(Default)]
pub struct Unix(String);
impl Tool for Unix {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let now = chrono::Utc::now().timestamp();
        ui.ctx().request_repaint_after_secs(1.0);
        row(ui, cx, "Now", &now.to_string());
        ui.separator();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.0).hint_text("1700000000, or 2026-12-31 18:00"));
            if ui.button("Now").clicked() {
                self.0 = now.to_string();
            }
        });
        let t = self.0.trim();
        if t.is_empty() {
            return;
        }
        if let Some((here, utc)) = t.parse().ok().and_then(dates::from_unix) {
            row(ui, cx, "Here", &here);
            row(ui, cx, "In UTC", &utc);
            return;
        }
        let d = ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M"].iter().find_map(|f| chrono::NaiveDateTime::parse_from_str(&t.replace('T', " "), f).ok()).or_else(|| t.parse::<NaiveDate>().ok()?.and_hms_opt(0, 0, 0));
        match d {
            Some(d) => {
                if let Some(l) = d.and_local_timezone(chrono::Local).earliest() {
                    row(ui, cx, "If it is here", &l.timestamp().to_string());
                }
                row(ui, cx, "If it is UTC", &d.and_utc().timestamp().to_string());
            }
            None => problem(ui, "Write a number of seconds, or a date such as 2026-12-31 18:00"),
        }
    }
}
