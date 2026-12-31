use super::*;
use crate::logic::{codes, text};

#[derive(Default)]
pub struct Counter(String);
impl Tool for Counter {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        area(ui, "text", &mut self.0, "Write or paste a text", 10);
        let c = text::count(&self.0);
        answer(ui, cx, &format!("{} words", c.words));
        let time = |s: usize| if s < 60 { format!("{s} s") } else { format!("{} min {} s", s / 60, s % 60) };
        for (n, t) in [("Letters", c.letters.to_string()), ("Without spaces", c.without_spaces.to_string()), ("Sentences", c.sentences.to_string()), ("Lines", c.lines.to_string()), ("Paragraphs", c.paragraphs.to_string()), ("To read", time(c.read)), ("To say aloud", time(c.speak))] {
            row(ui, cx, n, &t);
        }
        let f = text::frequent(&self.0, 10);
        if !f.is_empty() {
            ui.add_space(4.0);
            ui.label(format!("Used most: {}", f.iter().map(|(w, n)| format!("{w} ({n})")).collect::<Vec<_>>().join(", ")));
        }
    }
}

#[derive(Default)]
pub struct Cases(String);
impl Tool for Cases {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        area(ui, "text", &mut self.0, "Write or paste a text", 10);
        ui.horizontal_wrapped(|ui| for (c, name) in text::CASES {
            if ui.button(name).clicked() {
                self.0 = text::case(&self.0, c);
            }
        });
        if ui.button("Copy").clicked() {
            cx.copy(ui.ctx(), &*self.0);
        }
    }
}

#[derive(Default)]
pub struct Lines {
    text: String,
    undo: Vec<String>,
}
impl Tool for Lines {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        area(ui, "text", &mut self.text, "One thing on each line", 14);
        ui.horizontal_wrapped(|ui| for (l, name) in text::LINES {
            if ui.button(name).clicked() {
                let new = text::lines(&self.text, l);
                self.undo.push(std::mem::replace(&mut self.text, new));
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Copy").clicked() {
                cx.copy(ui.ctx(), &*self.text);
            }
            if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("Undo")).clicked() {
                self.text = self.undo.pop().unwrap_or_default();
            }
            ui.weak(format!("{} lines", self.text.lines().count()));
        });
    }
}

#[derive(Default)]
pub struct Find {
    text: String,
    what: String,
    with: String,
    pattern: bool,
    same_case: bool,
}
impl Tool for Find {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        egui::Grid::new("find").num_columns(2).spacing(vec2(8.0, 6.0)).show(ui, |ui| {
            for (name, t) in [("Find", &mut self.what), ("Replace with", &mut self.with)] {
                let l = ui.label(name);
                ui.add(egui::TextEdit::singleline(t).font(egui::TextStyle::Monospace).desired_width(ui.available_width().max(180.0))).labelled_by(l.id);
                ui.end_row();
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.pattern, "Pattern").on_hover_text("A regular expression. In the new text, $1 is the first part in brackets.");
            ui.checkbox(&mut self.same_case, "Same upper and lower case");
        });
        let hunt = text::hunt(&self.text, &self.what, &self.with, self.pattern, self.same_case);
        // The finds are marked in the text itself.
        let (mark, places) = (cx.colours.select, hunt.as_ref().map(|h| h.places.clone()).unwrap_or_default());
        let mut layout = |ui: &Ui, t: &dyn egui::TextBuffer, wrap: f32| {
            let t = t.as_str();
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = wrap;
            let f = |back: Color32| egui::TextFormat { font_id: egui::FontId::monospace(13.0), color: ui.visuals().text_color(), background: back, ..Default::default() };
            let mut at = 0;
            for (a, z) in places.iter().filter(|p| p.1 <= t.len() && t.is_char_boundary(p.0) && t.is_char_boundary(p.1)) {
                job.append(&t[at..*a], 0.0, f(Color32::TRANSPARENT));
                job.append(&t[*a..*z], 0.0, f(mark));
                at = *z;
            }
            job.append(&t[at..], 0.0, f(Color32::TRANSPARENT));
            ui.fonts_mut(|f| f.layout_job(job))
        };
        egui::ScrollArea::vertical().id_salt("in").max_height(190.0).show(ui, |ui| ui.add(egui::TextEdit::multiline(&mut self.text).hint_text("The text to look through").desired_rows(10).desired_width(f32::INFINITY).layouter(&mut layout)));
        match hunt {
            Err(e) => problem(ui, &e),
            Ok(h) => {
                ui.label(format!("Found {} times", h.count));
                if h.count > 0 {
                    result(ui, cx, "out", &h.result, 10);
                }
            }
        }
    }
}

pub struct Lorem(usize, usize);
impl Default for Lorem {
    fn default() -> Self {
        Lorem(3, 5)
    }
}
impl Tool for Lorem {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.add(egui::Slider::new(&mut self.0, 1..=30).text("paragraphs"));
        ui.add(egui::Slider::new(&mut self.1, 1..=12).text("sentences in each"));
        result(ui, cx, "out", &text::lorem(self.0, self.1), 18);
    }
}

#[derive(Default)]
pub struct Morse {
    a: String,
    b: String,
}
impl Tool for Morse {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.strong("Text");
        if area(ui, "a", &mut self.a, "SOS", 5).changed() {
            self.b = codes::morse(&self.a);
        }
        ui.strong("Morse");
        if area(ui, "b", &mut self.b, "... --- ...", 5).changed() {
            self.a = codes::from_morse(&self.b);
        }
        if ui.button("Copy the Morse code").clicked() {
            cx.copy(ui.ctx(), &*self.b);
        }
    }
}
