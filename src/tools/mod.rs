//! All the tools: what each is called, and its screen.

mod chance;
mod codes;
mod colour;
#[cfg(not(target_arch = "wasm32"))]
mod computer;
mod home;
mod more;
mod numbers;
mod pictures;
mod sound;
mod text;
mod time;

use eframe::egui::{self, Color32, RichText, Ui, vec2};
use hexa_ui::Palette;
use std::collections::BTreeMap;

/// What the tools need from the app around them.
pub struct Cx {
    pub now: f64,
    pub narrow: bool,
    pub colours: Palette,
    pub toast: Option<(String, f64)>,
    /// Small things that stay for the next time, by name.
    pub store: BTreeMap<String, String>,
    /// A file is wanted: the kinds, by their endings.
    pub pick: Option<&'static [&'static str]>,
    pub save: Option<(String, Vec<u8>)>,
    /// A file that was chosen or dropped, for the tool on the screen.
    pub file: Option<(String, Vec<u8>)>,
}
impl Cx {
    pub fn new() -> Cx {
        Cx { now: 0.0, narrow: false, colours: Palette::dark(&hexa_ui::TOOLS), toast: None, store: BTreeMap::new(), pick: None, save: None, file: None }
    }
    pub fn say(&mut self, t: impl Into<String>) {
        self.toast = Some((t.into(), self.now + 3.5));
    }
    pub fn copy(&mut self, ctx: &egui::Context, t: impl Into<String>) {
        ctx.copy_text(t.into());
        self.say("Copied");
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.store.get(key).map(String::as_str)
    }
    pub fn set(&mut self, key: &str, v: String) {
        if self.get(key) != Some(&v) {
            self.store.insert(key.into(), v);
        }
    }
}
impl Default for Cx {
    fn default() -> Self {
        Self::new()
    }
}

pub trait Tool {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx);
    /// Called for every tool in use with each picture, also while another one is on the screen.
    fn tick(&mut self, _: &egui::Context, _: &mut Cx) {}
    /// Goes on by itself, such as a running timer.
    fn running(&self) -> bool {
        false
    }
}

pub struct Entry {
    pub id: &'static str,
    pub name: &'static str,
    pub what: &'static str,
    /// More words to find it by.
    pub words: &'static str,
    pub group: &'static str,
    pub make: fn() -> Box<dyn Tool>,
}
pub const GROUPS: [&str; 8] = ["Numbers", "Time", "Text", "Codes", "Pictures and colours", "Chance", "Sound", "Everyday"];
#[cfg(not(target_arch = "wasm32"))]
pub const COMPUTER: &str = "Files on this computer";

macro_rules! tools {
    ($($(#[$m:meta])* $id:literal, $name:literal, $what:literal, $words:literal, $group:expr, $t:ty;)*) => {
        pub const ALL: &[Entry] = &[$($(#[$m])* Entry { id: $id, name: $name, what: $what, words: $words, group: $group, make: || Box::<$t>::default() },)*];
    };
}
tools! {
    "calc", "Calculator", "With functions, names and a history", "maths sum add sine root", "Numbers", numbers::Calculator;
    "units", "Units", "Length, weight, temperature and 12 more", "convert metre inch mile kilogram pound celsius fahrenheit litre gallon", "Numbers", numbers::Units;
    "percent", "Percentages", "Of, more, less and the change between two", "percent discount rise tax vat", "Numbers", numbers::Percent;
    "tip", "Tip and split", "What everybody pays", "restaurant bill share money", "Numbers", numbers::Tip;
    "loan", "Loan", "What a loan costs in a month and in all", "mortgage credit interest bank money", "Numbers", numbers::Loan;
    "savings", "Savings", "What becomes of money with interest", "compound interest bank money growth", "Numbers", numbers::Savings;
    "bases", "Number systems", "Decimal, binary, hexadecimal, Roman", "binary hex octal base roman numerals", "Numbers", numbers::Bases;
    "fraction", "Fractions", "Adds, takes away, multiplies and divides them", "fraction half third school maths", "Numbers", more::Fractions;
    "shapes", "Shapes", "Area, volume and angles", "triangle circle rectangle box ball cylinder cone geometry school", "Numbers", more::Shapes;
    "grades", "Average of grades", "Also when some count more", "grade average mean school marks weight", "Numbers", more::Grades;
    "stopwatch", "Stopwatch", "With rounds", "lap time sport", "Time", time::Stopwatch;
    "timer", "Timers", "Several at once, with a bell", "alarm countdown egg kitchen", "Time", time::Timers;
    "focus", "Focus timer", "Work and breaks in turn", "pomodoro study break", "Time", time::Focus;
    "clocks", "World clock", "The time in other cities", "time zone travel", "Time", time::Clocks;
    "between", "Days between dates", "Also weeks and working days", "date difference count holiday", "Time", time::Between;
    "adddays", "Date calculator", "A date plus or minus some days", "add days weeks months deadline", "Time", time::AddDays;
    "age", "Age and birthdays", "How old, and how long until the next one", "birthday born", "Time", time::Age;
    "unix", "Unix time", "Seconds since 1970 as a date", "timestamp epoch", "Time", time::Unix;
    "days", "Countdown to a day", "How long until a holiday or a birthday", "countdown event days left christmas", "Time", more::Countdown;
    "moon", "Moon", "How it looks, and the next full moon", "moon phase full new night sky", "Time", more::Moon;
    "count", "Word counter", "Words, letters, reading time", "characters sentences text length", "Text", text::Counter;
    "case", "Upper and lower case", "Nine ways to write the letters", "capital camel snake title", "Text", text::Cases;
    "lines", "Lines", "Sort, shuffle, number and tidy lines", "list duplicates order alphabetical", "Text", text::Lines;
    "find", "Find and replace", "Also with patterns", "regex search pattern regular expression", "Text", text::Find;
    "compare", "Compare two texts", "Line by line, with the differences marked", "diff difference changes", "Text", more::Compare;
    "table", "Table for Markdown", "From a spreadsheet or CSV", "csv markdown table excel convert", "Text", more::Table;
    "letters", "Letters of a text", "How often each one stands there", "frequency letter count alphabet cipher", "Text", more::Letters;
    "lorem", "Filler text", "Text without meaning for a layout", "lorem ipsum placeholder", "Text", text::Lorem;
    "morse", "Morse code", "Both ways", "sos dots dashes", "Text", text::Morse;
    "qr", "Make a QR code", "For a link, a text, a network or a person", "barcode wifi link share", "Codes", codes::Make;
    "barcode", "Make a barcode", "For goods, or for any short text", "ean upc isbn code 128 label shop", "Codes", codes::Barcode;
    "readqr", "Read a QR code", "From a picture", "scan barcode decode", "Codes", codes::Read;
    "password", "Passwords", "Made by chance, only on this device", "secure random generator", "Codes", codes::Passwords;
    "encode", "Encode and decode", "Base64, web addresses, HTML, hexadecimal", "base64 url percent html hex escape", "Codes", codes::Encode;
    "sums", "Checksums", "SHA-256, MD5 and others, of a text or a file", "hash sha md5 crc verify", "Codes", codes::Sums;
    "json", "JSON", "Make it readable, or small, and find mistakes", "format pretty minify validate", "Codes", codes::Json;
    "uuid", "UUIDs", "Names that nothing else has", "guid id unique", "Codes", codes::Uuids;
    "resize", "Change a picture", "Size and kind, without its hidden notes", "resize convert jpg png webp ico icon compress exif photo", "Pictures and colours", pictures::Change;
    "colour", "Colours", "HEX, RGB, HSL, CMYK and what goes with it", "color picker convert palette scheme", "Pictures and colours", colour::Colours;
    "contrast", "Contrast", "Whether a text can be read on its background", "accessibility wcag color", "Pictures and colours", colour::Contrast;
    "palette", "Colours of a picture", "Its main colours", "palette extract color photo", "Pictures and colours", colour::OfPicture;
    "screen", "Screen test", "Finds broken dots", "dead pixel monitor white light lamp", "Pictures and colours", home::Screen;
    "dice", "Dice", "Any number, with 2 to 100 sides", "roll d20 game", "Chance", chance::Dice;
    "coin", "Coin", "Heads or tails", "flip toss decide", "Chance", chance::Coin;
    "number", "Random numbers", "Between two others, also without doubles", "lottery draw", "Chance", chance::Numbers;
    "pick", "Pick from a list", "Chance decides", "winner raffle choose name wheel", "Chance", chance::Pick;
    "wheel", "Wheel of chance", "Spin it, and it picks one", "spin wheel fortune decide raffle", "Chance", more::Wheel;
    "teams", "Teams", "Shares names out fairly", "groups split players", "Chance", chance::Teams;
    "metronome", "Metronome", "Also by tapping", "beat tempo bpm music", "Sound", sound::Metronome;
    "tone", "Tone", "Any pitch, to tune by or to test speakers", "frequency hertz tuner note sine", "Sound", sound::Tone;
    "hiss", "Noise", "Even noise to sleep or work with", "white pink brown sleep rain focus", "Sound", sound::Noise;
    "price", "Compare prices", "Which package is cheaper", "shopping unit price per kilo", "Everyday", home::Price;
    "kitchen", "Kitchen measures", "Cups and spoons into grams", "cooking baking recipe flour", "Everyday", home::Kitchen;
    "recipe", "Recipe for more people", "Changes every amount in it", "cooking scale servings", "Everyday", home::Recipe;
    "fuel", "Cost of a trip", "Fuel and what each one pays", "car petrol gas travel", "Everyday", home::Fuel;
    "bmi", "Body mass index", "From height and weight", "bmi health", "Everyday", home::Bmi;
    "shopping", "Shopping list", "Tick off what is in the basket", "shopping list groceries to do", "Everyday", more::Shopping;
    "habits", "Habits", "Tick off each day what you want to do", "habit streak routine daily tracker goals", "Everyday", more::Habits;
    "reaction", "Reaction test", "How fast you press when it turns green", "reflex speed game milliseconds", "Everyday", more::Reaction;
    "typing", "Typing test", "Words a minute", "typing speed keyboard wpm", "Everyday", more::Typing;
    "score", "Scoreboard", "Points for up to eight", "game count points", "Everyday", home::Score;
    "tally", "Counters", "Counts whatever you like", "click tally people", "Everyday", home::Tally;
    "ruler", "Ruler", "Measures on the screen", "length centimetre inch measure", "Everyday", home::Ruler;
    #[cfg(not(target_arch = "wasm32"))]
    "rename", "Rename many files", "With a preview, and it can be undone", "batch bulk photos names", COMPUTER, computer::Rename;
    #[cfg(not(target_arch = "wasm32"))]
    "doubles", "Find doubles", "Files with the same content", "duplicate clean space", COMPUTER, computer::Doubles;
    #[cfg(not(target_arch = "wasm32"))]
    "space", "What takes up space", "The largest folders and files", "disk usage size full drive", COMPUTER, computer::Space;
}
pub fn groups() -> impl Iterator<Item = &'static str> {
    #[cfg(not(target_arch = "wasm32"))]
    return GROUPS.into_iter().chain([COMPUTER]);
    #[cfg(target_arch = "wasm32")]
    GROUPS.into_iter()
}
/// Tools for a few words: those with all of them, best match first.
pub fn search(t: &str) -> Vec<&'static Entry> {
    let words: Vec<String> = t.to_lowercase().split_whitespace().map(String::from).collect();
    let mut v: Vec<(usize, &Entry)> = ALL.iter().filter_map(|e| {
        let (name, rest) = (e.name.to_lowercase(), format!("{} {} {}", e.what, e.words, e.group).to_lowercase());
        let mut s = 0;
        for w in &words {
            s += if name.starts_with(w.as_str()) { 0 } else if name.contains(w.as_str()) { 1 } else if rest.split(|c: char| !c.is_alphanumeric()).any(|r| r.starts_with(w.as_str())) { 2 } else if rest.contains(w.as_str()) { 3 } else { return None };
        }
        Some((s, e))
    }).collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

// Pieces that many tools share ------------------------------------------------------------

/// Gives a field without words beside it a name for screen readers.
trait Named {
    fn named(self, name: &str) -> Self;
}
impl Named for egui::Response {
    fn named(self, name: &str) -> Self {
        self.ctx.accesskit_node_builder(self.id, |b| b.set_label(name));
        self
    }
}

/// Words of an even width, so that what follows stands in a column.
fn side(ui: &mut Ui, width: f32, t: RichText) -> egui::Response {
    ui.allocate_ui_with_layout(vec2(width, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_width(width);
        ui.add(egui::Label::new(t).truncate())
    }).inner
}

/// A field for a number. It turns red when it is none.
fn number(ui: &mut Ui, label: &str, t: &mut String, unit: &str) -> Option<f64> {
    let n = crate::logic::number(t);
    let bad = n.is_none() && !t.trim().is_empty();
    ui.horizontal(|ui| {
        let l = side(ui, 150.0, label.into());
        let red = ui.visuals().error_fg_color;
        let mut e = egui::TextEdit::singleline(t).desired_width(110.0);
        if bad {
            e = e.text_color(red);
        }
        ui.add(e).labelled_by(l.id);
        ui.weak(unit);
    });
    n
}
/// The answer, large, with a button that copies it.
fn answer(ui: &mut Ui, cx: &mut Cx, t: &str) {
    ui.add_space(6.0);
    egui::Frame::new().fill(cx.colours.raised).corner_radius(8).inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Copy").clicked() {
                    cx.copy(ui.ctx(), t.replace('\u{a0}', ""));
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(RichText::new(t).size(24.0).family(egui::FontFamily::Name(hexa_ui::BOLD.into()))).wrap().selectable(true)));
            });
        });
    });
    ui.add_space(6.0);
}
/// One of several answers.
fn row(ui: &mut Ui, cx: &mut Cx, name: &str, t: &str) {
    ui.horizontal(|ui| {
        side(ui, 112.0, RichText::new(name).color(cx.colours.dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Copy").on_hover_text(format!("Copies {name}")).clicked() {
                cx.copy(ui.ctx(), t.replace('\u{a0}', ""));
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(RichText::new(t).monospace()).truncate().selectable(true)));
        });
    });
}
fn area(ui: &mut Ui, id: &str, t: &mut String, hint: &str, rows: usize) -> egui::Response {
    egui::ScrollArea::vertical().id_salt(id).max_height(rows as f32 * 17.0 + 12.0).show(ui, |ui| ui.add(egui::TextEdit::multiline(t).hint_text(hint).desired_rows(rows).desired_width(f32::INFINITY)).named(if hint.is_empty() { id } else { hint })).inner
}
/// A text that can only be read and copied.
fn result(ui: &mut Ui, cx: &mut Cx, id: &str, t: &str, rows: usize) {
    ui.horizontal(|ui| {
        ui.strong("Result");
        if ui.button("Copy").clicked() {
            cx.copy(ui.ctx(), t);
        }
    });
    egui::ScrollArea::vertical().id_salt(id).max_height(rows as f32 * 17.0 + 12.0).show(ui, |ui| ui.add(egui::TextEdit::multiline(&mut &*t).desired_rows(rows).desired_width(f32::INFINITY)).named("Result"));
}
fn problem(ui: &mut Ui, t: &str) {
    ui.colored_label(ui.visuals().error_fg_color, t);
}
/// One of a few, side by side.
fn choice<T: PartialEq + Copy>(ui: &mut Ui, now: &mut T, all: &[(T, &str)]) {
    ui.horizontal_wrapped(|ui| all.iter().for_each(|(v, t)| _ = ui.selectable_value(now, *v, *t)));
}
fn main_button(ui: &mut Ui, t: &str) -> bool {
    hexa_ui::primary(ui, &hexa_ui::TOOLS, t).clicked()
}
fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
fn huge(ui: &mut Ui, t: &str) {
    let size = if ui.available_width() < 420.0 { 52.0 } else { 72.0 };
    ui.vertical_centered(|ui| ui.label(RichText::new(t).size(size).monospace()));
}
