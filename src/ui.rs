//! The window: the list of tools, and the tool that is open.

use crate::tools::{self, Cx, Entry, Tool};
use eframe::egui::{self, Frame, Key, Margin, Modifiers, Panel, RichText, Ui, vec2};
use hexa_ui::{Palette, TOOLS};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub dark: Option<bool>,
    pub favourites: Vec<String>,
    pub recent: Vec<String>,
    pub last: String,
    pub store: BTreeMap<String, String>,
}
type Write = Box<dyn Fn(&str)>;

pub struct App {
    pub settings: Settings,
    saved: Settings,
    write: Option<Write>,
    pub open: Option<&'static Entry>,
    made: HashMap<&'static str, Box<dyn Tool>>,
    pub cx: Cx,
    search: String,
    /// The first result is taken with Enter.
    focus: bool,
    dark: Option<Option<bool>>,
}

impl App {
    pub fn new(ctx: &egui::Context, saved: Option<&str>, write: Option<Write>) -> App {
        ctx.set_fonts(hexa_ui::fonts());
        hexa_ui::install(ctx, &TOOLS);
        hexa_ui::motion(ctx, !crate::motion::reduced());
        let settings: Settings = saved.and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
        let cx = Cx { store: settings.store.clone(), ..Default::default() };
        App { saved: settings.clone(), settings, write, open: None, made: HashMap::new(), cx, search: String::new(), focus: true, dark: None }
    }
    pub fn go(&mut self, id: &str) {
        let Some(e) = tools::ALL.iter().find(|e| e.id == id) else { return };
        self.open = Some(e);
        self.cx.file = None;
        self.search.clear();
        self.settings.recent.retain(|r| r != id);
        self.settings.recent.insert(0, id.into());
        self.settings.recent.truncate(6);
    }
    fn home(&mut self) {
        (self.open, self.focus) = (None, true);
        self.cx.file = None;
    }
    pub fn arrive(&mut self, name: String, bytes: Vec<u8>) {
        self.cx.file = Some((name, bytes));
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if self.dark != Some(self.settings.dark) {
            self.dark = Some(self.settings.dark);
            ctx.set_theme(match self.settings.dark { None => egui::ThemePreference::System, Some(true) => egui::ThemePreference::Dark, Some(false) => egui::ThemePreference::Light });
        }
        hexa_ui::follow_touch(&ctx);
        self.cx.now = ctx.input(|i| i.time);
        self.cx.narrow = hexa_ui::narrow(&ctx);
        self.cx.colours = Palette::new(&TOOLS, ctx.global_style().visuals.dark_mode);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(f) = ctx.input(|i| i.raw.dropped_files.first().cloned()) {
            self.load(f.path());
        }
        for t in self.made.values_mut() {
            t.tick(&ctx, &mut self.cx);
        }
        let p = self.cx.colours;
        let typing = ctx.memory(|m| m.focused()).is_some();
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K) || i.consume_key(Modifiers::COMMAND, Key::F)) {
            self.home();
        }
        hexa_ui::strip(ui, &TOOLS);
        let bar = Frame::new().fill(p.panel).inner_margin(Margin::symmetric(10, 8));
        let wide = !self.cx.narrow;
        Panel::top("top").frame(bar).show(ui, |ui| self.top(ui));
        if wide && self.open.is_some() {
            Panel::left("list").frame(bar).default_size(230.0).size_range(170.0..=360.0).show(ui, |ui| egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.list(ui)));
        }
        egui::CentralPanel::default().frame(Frame::new().fill(p.window).inner_margin(Margin::symmetric(if wide { 24 } else { 12 }, 14))).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(self.open.map_or("home", |e| e.id)).auto_shrink(false).show(ui, |ui| match self.open {
                Some(e) => {
                    ui.set_max_width(ui.available_width().min(680.0));
                    self.made.entry(e.id).or_insert_with(e.make).show(ui, &mut self.cx);
                    ui.add_space(20.0);
                }
                None => self.start(ui),
            });
        });
        // A tool that has its own use for Escape has taken it by now.
        if self.open.is_some() && !typing && !egui::Popup::is_any_open(&ctx) && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.home();
        }
        self.toast(&ctx);
        #[cfg(target_arch = "wasm32")]
        crate::web::can_back(self.open.is_some());
        self.files(&ctx);
        self.settings.store.clone_from(&self.cx.store);
        if self.settings != self.saved && !ctx.input(|i| i.pointer.any_down()) {
            self.saved = self.settings.clone();
            if let (Some(w), Ok(t)) = (&self.write, serde_json::to_string(&self.settings)) {
                w(&t);
            }
        }
    }

    fn top(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            match self.open {
                Some(e) => {
                    if ui.button("‹ All tools").on_hover_text("Escape").clicked() {
                        self.home();
                    }
                    ui.add(egui::Label::new(RichText::new(e.name).heading()).truncate());
                }
                None => _ = ui.heading("HexaTools"),
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button("Menu", |ui| {
                    for (t, v) in [("Like the system", None), ("Dark", Some(true)), ("Light", Some(false))] {
                        if ui.radio(self.settings.dark == v, t).clicked() {
                            self.settings.dark = v;
                            ui.close();
                        }
                    }
                    ui.separator();
                    ui.weak(concat!("HexaTools ", env!("CARGO_PKG_VERSION")));
                    ui.weak("Everything happens on this device.");
                });
                if let Some(e) = self.open {
                    let on = self.settings.favourites.iter().any(|f| f == e.id);
                    let r = ui.button(if on { "★" } else { "☆" }).on_hover_text(if on { "Take off the favourites" } else { "Put with the favourites" });
                    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, "Favourite"));
                    if r.clicked() {
                        if on { self.settings.favourites.retain(|f| f != e.id) } else { self.settings.favourites.push(e.id.into()) }
                    }
                }
            });
        });
    }

    fn list(&mut self, ui: &mut Ui) {
        let mut to = None;
        let now = self.open.map_or("", |e| e.id);
        let line = |ui: &mut Ui, e: &Entry, running: bool| {
            let t = if running { format!("{} •", e.name) } else { e.name.into() };
            ui.add_sized(vec2(ui.available_width(), 24.0), egui::Button::selectable(e.id == now, t).right_text("")).clicked()
        };
        for g in tools::groups() {
            ui.weak(g);
            for e in tools::ALL.iter().filter(|e| e.group == g) {
                if line(ui, e, self.made.get(e.id).is_some_and(|t| t.running())) {
                    to = Some(e.id);
                }
            }
            ui.add_space(6.0);
        }
        if let Some(t) = to {
            self.go(t);
        }
    }

    fn start(&mut self, ui: &mut Ui) {
        let mut to = None;
        let e = ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(format!("Search {} tools", tools::ALL.len())).desired_width(ui.available_width().min(420.0)).margin(Margin::symmetric(10, 8)));
        if std::mem::take(&mut self.focus) && !hexa_ui::touched(ui.ctx()) {
            e.request_focus();
        }
        ui.add_space(8.0);
        let by_id = |v: &[String]| -> Vec<&'static Entry> { v.iter().filter_map(|id| tools::ALL.iter().find(|e| e.id == id)).collect() };
        if !self.search.trim().is_empty() {
            let found = tools::search(&self.search);
            if e.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                to = found.first().map(|e| e.id);
            }
            if found.is_empty() {
                ui.label("No tool has this name.");
            }
            to = to.or(self.tiles(ui, &found));
        } else {
            let running: Vec<_> = tools::ALL.iter().filter(|e| self.made.get(e.id).is_some_and(|t| t.running())).collect();
            for (name, v) in [("Running", running), ("Favourites", by_id(&self.settings.favourites)), ("Used last", by_id(&self.settings.recent))] {
                if !v.is_empty() {
                    ui.label(RichText::new(name).strong());
                    to = to.or(ui.push_id(name, |ui| self.tiles(ui, &v)).inner);
                    ui.add_space(10.0);
                }
            }
            for g in tools::groups() {
                ui.label(RichText::new(g).strong());
                let v: Vec<_> = tools::ALL.iter().filter(|e| e.group == g).collect();
                to = to.or(self.tiles(ui, &v));
                ui.add_space(10.0);
            }
        }
        if let Some(t) = to {
            self.go(t);
        }
    }

    fn tiles(&self, ui: &mut Ui, all: &[&'static Entry]) -> Option<&'static str> {
        let gap = 8.0;
        let room = ui.available_width();
        let columns = ((room + gap) / (if self.cx.narrow { 150.0 } else { 220.0 } + gap)).floor().max(1.0);
        let size = vec2((room + gap) / columns - gap, if self.cx.narrow { 66.0 } else { 58.0 });
        let p = &self.cx.colours;
        let mut hit = None;
        for r in all.chunks(columns as usize) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for e in r {
                    let (r, resp) = ui.allocate_exact_size(size, egui::Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, e.name));
                    let on = resp.hovered() || resp.has_focus();
                    ui.painter().rect_filled(r, 8.0, if on { p.hover } else { p.raised });
                    if resp.has_focus() {
                        ui.painter().rect_stroke(r, 8.0, egui::Stroke::new(1.5, p.accent), egui::StrokeKind::Inside);
                    }
                    let text = |t: &str, size: f32, c, rows: usize| {
                        let mut j = egui::text::LayoutJob::simple(t.into(), egui::FontId::proportional(size), c, r.width() - 20.0);
                        j.wrap.max_rows = rows;
                        ui.painter().layout_job(j)
                    };
                    let (a, b) = (text(e.name, 14.5, p.text, 1), text(e.what, 11.5, p.dim, 2));
                    let top = r.center().y - (a.size().y + b.size().y + 2.0) / 2.0;
                    let h = a.size().y;
                    ui.painter().galley(egui::pos2(r.left() + 10.0, top), a, p.text);
                    ui.painter().galley(egui::pos2(r.left() + 10.0, top + h + 2.0), b, p.dim);
                    if resp.clicked() {
                        hit = Some(e.id);
                    }
                }
            });
        }
        hit
    }

    fn toast(&mut self, ctx: &egui::Context) {
        let Some((t, end)) = &self.cx.toast else { return };
        let left = (*end - self.cx.now) as f32;
        if left <= 0.0 {
            self.cx.toast = None;
            return;
        }
        ctx.request_repaint_after_secs(left + 0.05);
        let p = &self.cx.colours;
        egui::Area::new(egui::Id::unique("toast")).order(egui::Order::Foreground).anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -24.0)).interactable(false).show(ctx, |ui| {
            Frame::new().fill(p.active).corner_radius(8).inner_margin(Margin::symmetric(14, 9)).show(ui, |ui| ui.label(t));
        });
    }

    fn files(&mut self, ctx: &egui::Context) {
        let (pick, save) = (self.cx.pick.take(), self.cx.save.take());
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(k) = pick {
                crate::web::pick(ctx, k);
            }
            if let Some((n, b)) = save {
                crate::web::download(&n, &b);
            }
            if let Some((n, b)) = crate::web::arrived(ctx) {
                self.arrive(n, b);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(k) = pick {
                let d = rfd::FileDialog::new();
                let d = if k.is_empty() { d } else { d.add_filter("Files", k) };
                if let Some(f) = d.pick_file() {
                    self.load(&f);
                    ctx.request_repaint();
                }
            }
            if let Some((n, b)) = save
                && let Some(f) = rfd::FileDialog::new().set_file_name(&n).save_file()
            {
                match std::fs::write(&f, b) {
                    Ok(()) => self.cx.say(format!("Saved as {}", f.file_name().unwrap_or_default().to_string_lossy())),
                    Err(e) => self.cx.say(format!("It cannot be saved there: {e}")),
                }
                ctx.request_repaint();
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn load(&mut self, f: &std::path::Path) {
        let big = std::fs::metadata(f).is_ok_and(|m| m.len() > 2_000_000_000);
        match std::fs::read(f) {
            _ if big => self.cx.say("This file is too large"),
            Ok(b) => self.arrive(f.file_name().unwrap_or_default().to_string_lossy().into_owned(), b),
            Err(e) => self.cx.say(format!("It cannot be opened: {e}")),
        }
    }
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.show(ui);
    }
}
