use super::*;
use crate::logic::files::{self, Part, Rule, Same};
use crate::logic::picture::size;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, mpsc};

/// Work that takes long, away from the window.
struct Job<T> {
    rx: mpsc::Receiver<T>,
    stop: Arc<AtomicBool>,
    seen: Arc<AtomicU64>,
}
impl<T: Send + 'static> Job<T> {
    fn new(ctx: &egui::Context, f: impl FnOnce(&AtomicBool, &AtomicU64) -> T + Send + 'static) -> Job<T> {
        let (tx, rx) = mpsc::channel();
        let (stop, seen) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicU64::new(0)));
        let (s, n, ctx) = (stop.clone(), seen.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(f(&s, &n));
            ctx.request_repaint();
        });
        Job { rx, stop, seen }
    }
    /// Shows how far it is, with a button to stop.
    fn wait(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(format!("{} files", self.seen.load(Relaxed)));
            if ui.button("Stop").clicked() {
                self.stop.store(true, Relaxed);
            }
        });
        ui.ctx().request_repaint_after_secs(0.2);
    }
}
impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}
fn folder() -> Option<PathBuf> {
    rfd::FileDialog::new().pick_folder()
}
fn name(p: &std::path::Path) -> String {
    p.file_name().map_or(p.display().to_string(), |n| n.to_string_lossy().into_owned())
}
/// Opens the folder of a file, with the file chosen where the system can do that.
fn reveal(p: &std::path::Path) {
    #[cfg(windows)]
    let r = {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display())).spawn()
    };
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg("-R").arg(p).spawn();
    #[cfg(not(any(windows, target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(p.parent().unwrap_or(p)).spawn();
    let _ = r;
}

#[derive(Default)]
pub struct Rename {
    pub dir: Option<PathBuf>,
    old: Vec<String>,
    only: String,
    rule: Rule,
    undo: Option<(Vec<String>, Vec<String>)>,
}
impl Rename {
    pub fn read(&mut self) {
        let Some(d) = &self.dir else { return };
        self.old = std::fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_file())).filter_map(|e| e.file_name().into_string().ok()).collect();
        self.old.sort_by(|a, b| crate::logic::text::natural(a, b));
    }
}
impl Tool for Rename {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal(|ui| {
            if ui.button("Choose a folder…").clicked() && let Some(d) = folder() {
                (self.dir, self.undo) = (Some(d), None);
                self.read();
            }
            if let Some(d) = &self.dir {
                ui.add(egui::Label::new(d.display().to_string()).truncate());
            }
        });
        let Some(dir) = self.dir.clone() else { return drop(ui.weak("Nothing changes before you press Rename.")) };
        let r = &mut self.rule;
        egui::Grid::new("rule").num_columns(4).spacing(vec2(8.0, 6.0)).show(ui, |ui| {
            for (i, (l, t)) in [("Find", &mut r.find), ("Replace with", &mut r.with), ("Put before", &mut r.before), ("Put after", &mut r.after), ("Only files with", &mut self.only)].into_iter().enumerate() {
                let l = ui.label(l);
                ui.add(egui::TextEdit::singleline(t).desired_width(130.0)).labelled_by(l.id);
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut r.lower, "lower case");
            ui.checkbox(&mut r.number, "Number them");
            if r.number {
                ui.add(egui::DragValue::new(&mut r.start).range(0..=1_000_000).prefix("from ")).named("First number");
            }
        });
        let only = self.only.to_lowercase();
        let old: Vec<String> = self.old.iter().filter(|n| n.to_lowercase().contains(&only)).cloned().collect();
        let new = files::names(&old, r);
        let changed = old.iter().zip(&new).filter(|(a, b)| a != b).count();
        let bad = files::problem(&dir, &old, &new);
        ui.horizontal(|ui| {
            ui.add_enabled_ui(changed > 0 && bad.is_none(), |ui| if main_button(ui, &format!("Rename {changed} files")) {
                match files::rename(&dir, &old, &new) {
                    Ok(n) => {
                        cx.say(format!("{n} files have new names"));
                        self.undo = Some((new.clone(), old.clone()));
                        self.rule = Rule { start: self.rule.start, ..Default::default() };
                        self.only.clear();
                    }
                    Err(e) => cx.say(e),
                }
                self.read();
            });
            if let Some((a, b)) = self.undo.clone() && ui.button("Undo").clicked() {
                match files::rename(&dir, &a, &b) {
                    Ok(_) => {
                        cx.say("The old names are back");
                        self.undo = None;
                    }
                    Err(e) => cx.say(e),
                }
                self.read();
            }
        });
        if let Some(e) = bad {
            problem(ui, &e);
        }
        egui::ScrollArea::vertical().id_salt("names").max_height(360.0).show_rows(ui, 22.0, old.len(), |ui, rows| {
            let w = ui.available_width() / 2.0 - 12.0;
            for i in rows {
                ui.horizontal(|ui| {
                    side(ui, w, RichText::new(&old[i]).color(cx.colours.dim));
                    let t = RichText::new(&new[i]);
                    side(ui, w, if old[i] != new[i] { t.strong() } else { t });
                });
            }
        });
    }
}

#[derive(Default)]
pub struct Doubles {
    dir: Option<PathBuf>,
    job: Option<Job<Vec<Same>>>,
    found: Option<Vec<Same>>,
    /// Files to throw away.
    marked: std::collections::HashSet<PathBuf>,
    sure: bool,
}
impl Tool for Doubles {
    fn running(&self) -> bool {
        self.job.is_some()
    }
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(r) = self.job.as_ref().and_then(|j| j.rx.try_recv().ok()) {
            (self.found, self.job) = (Some(r), None);
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(self.job.is_none(), egui::Button::new("Choose a folder…")).clicked() && let Some(d) = folder() {
                let at = d.clone();
                *self = Doubles { dir: Some(d), job: Some(Job::new(ui.ctx(), move |stop, seen| files::doubles(&at, stop, seen))), ..Default::default() };
            }
            if let Some(d) = &self.dir {
                ui.add(egui::Label::new(d.display().to_string()).truncate());
            }
        });
        if let Some(j) = &self.job {
            return j.wait(ui);
        }
        let Some(found) = &mut self.found else { return drop(ui.weak("Looks for files with exactly the same content, whatever their names are. It changes nothing by itself.")) };
        if found.is_empty() {
            return drop(ui.label("There are no doubles here."));
        }
        let waste: u64 = found.iter().map(|s| s.size * (s.files.len() as u64 - 1)).sum();
        ui.label(format!("{} files have doubles. Without them, {} would be free.", found.len(), size(waste)));
        ui.horizontal_wrapped(|ui| {
            if ui.button("Mark all but the oldest").clicked() {
                self.marked = found.iter().flat_map(|s| s.files[1..].iter().cloned()).collect();
            }
            if ui.button("Mark none").clicked() {
                self.marked.clear();
            }
            if ui.add_enabled(!self.marked.is_empty(), egui::Button::new(format!("Move {} to the recycle bin…", self.marked.len()))).clicked() {
                self.sure = true;
            }
        });
        egui::ScrollArea::vertical().id_salt("doubles").max_height(420.0).show(ui, |ui| {
            for s in found.iter().take(500) {
                ui.strong(format!("{}, {} times", size(s.size), s.files.len()));
                for f in &s.files {
                    ui.horizontal(|ui| {
                        let mut on = self.marked.contains(f);
                        // One of them always stays.
                        let last = !on && s.files.iter().filter(|f| !self.marked.contains(*f)).count() <= 1;
                        if ui.add_enabled(!last, egui::Checkbox::without_text(&mut on)).on_disabled_hover_text("One has to stay").changed() {
                            if on { self.marked.insert(f.clone()); } else { self.marked.remove(f); }
                        }
                        if ui.button("Show").clicked() {
                            reveal(f);
                        }
                        ui.add(egui::Label::new(f.display().to_string()).truncate()).on_hover_text(f.display().to_string());
                    });
                }
                ui.add_space(4.0);
            }
            if found.len() > 500 {
                ui.weak("These are the 500 largest.");
            }
        });
        if self.sure {
            let mut close = false;
            egui::Modal::new(egui::Id::unique("sure")).show(ui.ctx(), |ui| {
                ui.set_width(hexa_ui::fit(ui.ctx(), 380.0));
                ui.heading("Move them to the recycle bin?");
                ui.label(format!("{} files will be moved. One of each stays. You can get them back from the recycle bin.", self.marked.len()));
                ui.horizontal(|ui| {
                    if main_button(ui, "Move") {
                        let (mut done, mut failed) = (0, 0);
                        for s in found.iter_mut() {
                            // Looks again: a file may have changed since the search.
                            let Some(keep) = s.files.iter().find(|f| !self.marked.contains(*f)).cloned() else { continue };
                            s.files.retain(|f| {
                                if !self.marked.contains(f) {
                                    return true;
                                }
                                let ok = files::equal(&keep, f) && trash::delete(f).is_ok();
                                if ok { done += 1 } else { failed += 1 }
                                !ok
                            });
                        }
                        found.retain(|s| s.files.len() > 1);
                        self.marked.clear();
                        cx.say(if failed == 0 { format!("{done} files are in the recycle bin") } else { format!("{done} files moved; {failed} were in use or have changed, and stay") });
                        close = true;
                    }
                    close |= ui.button("Cancel").clicked();
                });
                close |= ui.input(|i| i.key_pressed(egui::Key::Escape));
            });
            self.sure = !close;
        }
    }
}

#[derive(Default)]
pub struct Space {
    dir: Option<PathBuf>,
    top: Option<PathBuf>,
    job: Option<Job<Result<Vec<Part>, String>>>,
    found: Option<Result<Vec<Part>, String>>,
}
impl Space {
    fn go(&mut self, ctx: &egui::Context, d: PathBuf) {
        let at = d.clone();
        self.dir = Some(d);
        self.found = None;
        self.job = Some(Job::new(ctx, move |stop, seen| files::sizes(&at, stop, seen)));
    }
}
impl Tool for Space {
    fn running(&self) -> bool {
        self.job.is_some()
    }
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(r) = self.job.as_ref().and_then(|j| j.rx.try_recv().ok()) {
            (self.found, self.job) = (Some(r), None);
        }
        let mut to = None;
        ui.horizontal(|ui| {
            if ui.button("Choose a folder…").clicked() && let Some(d) = folder() {
                self.top = Some(d.clone());
                to = Some(d);
            }
            if self.dir != self.top && ui.button("Up").clicked() {
                to = self.dir.as_ref().and_then(|d| d.parent()).map(|p| p.to_path_buf());
            }
            if let Some(d) = &self.dir {
                ui.add(egui::Label::new(d.display().to_string()).truncate());
            }
        });
        if let Some(j) = &self.job {
            j.wait(ui);
        }
        match &self.found {
            None if self.dir.is_none() => _ = ui.weak("Shows which folders and files are the largest. It changes nothing."),
            None => {}
            Some(Err(e)) => problem(ui, e),
            Some(Ok(parts)) => {
                let all: u64 = parts.iter().map(|p| p.size).sum();
                ui.label(format!("{} in {} files", size(all), parts.iter().map(|p| p.files).sum::<u64>()));
                egui::ScrollArea::vertical().id_salt("parts").max_height(460.0).show_rows(ui, 26.0, parts.len(), |ui, rows| for p in &parts[rows] {
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), egui::Sense::click());
                    let n = name(&p.path);
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &n));
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 5.0, cx.colours.hover);
                    }
                    let mut bar = r.shrink2(vec2(0.0, 2.0));
                    bar.set_width(r.width() * (p.size as f64 / all.max(1) as f64) as f32);
                    ui.painter().rect_filled(bar, 4.0, cx.colours.select);
                    ui.painter().with_clip_rect(egui::Rect::from_min_max(r.min, r.max - vec2(90.0, 0.0))).text(r.left_center() + vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, if p.folder { format!("{n} ›") } else { n }, egui::FontId::proportional(13.0), cx.colours.text);
                    ui.painter().text(r.right_center() - vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, size(p.size), egui::FontId::proportional(13.0), cx.colours.text);
                    if resp.clicked() {
                        if p.folder { to = Some(p.path.clone()) } else { reveal(&p.path) }
                    }
                });
            }
        }
        if let Some(d) = to {
            self.go(ui.ctx(), d);
        }
    }
}
