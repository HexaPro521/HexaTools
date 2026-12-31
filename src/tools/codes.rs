use super::*;
use crate::logic::{bars::{self, Bars}, chance, codes, qr};

pub struct Make {
    kind: u8,
    f: [String; 6],
    hidden: bool,
    strong: bool,
    ink: [u8; 3],
}
impl Default for Make {
    fn default() -> Self {
        Make { kind: 0, f: Default::default(), hidden: false, strong: false, ink: [0; 3] }
    }
}
impl Tool for Make {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        choice(ui, &mut self.kind, &[(0, "Link or text"), (1, "Wi-Fi"), (2, "Person")]);
        let field = |ui: &mut Ui, name: &str, t: &mut String| {
            ui.horizontal(|ui| {
                let l = side(ui, 90.0, name.into());
                ui.add(egui::TextEdit::singleline(t).desired_width(ui.available_width().min(320.0))).labelled_by(l.id);
            });
        };
        let [text, net, pass, name, phone, mail] = &mut self.f;
        let t = match self.kind {
            0 => {
                area(ui, "text", text, "https://…", 3);
                text.clone()
            }
            1 => {
                field(ui, "Network", net);
                field(ui, "Password", pass);
                ui.checkbox(&mut self.hidden, "The network is hidden");
                if net.is_empty() { String::new() } else { qr::wifi(net, pass, self.hidden) }
            }
            _ => {
                field(ui, "Name", name);
                field(ui, "Telephone", phone);
                field(ui, "E-mail", mail);
                if name.is_empty() { String::new() } else { qr::person(name, phone, mail) }
            }
        };
        ui.horizontal(|ui| {
            ui.color_edit_button_srgb(&mut self.ink).named("Colour");
            ui.label("Colour");
            ui.checkbox(&mut self.strong, "Sturdy").on_hover_text("It can still be read when a part is dirty or covered, but has more dots.");
        });
        if t.is_empty() {
            ui.weak("Nothing leaves this device: the code is made here.");
            return;
        }
        let code = match qr::make(&t, self.strong) {
            Ok(c) => c,
            Err(e) => return problem(ui, &e),
        };
        let side = ui.available_width().min(280.0);
        let (r, resp) = ui.allocate_exact_size(vec2(side, side), egui::Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "The QR code"));
        ui.painter().rect_filled(r, 6.0, Color32::WHITE);
        let d = side / (code.size + 8) as f32;
        let mut m = egui::Mesh::default();
        for i in (0..code.dark.len()).filter(|i| code.dark[*i]) {
            let at = r.min + vec2((i % code.size + 4) as f32, (i / code.size + 4) as f32) * d;
            m.add_colored_rect(egui::Rect::from_min_size(at, vec2(d, d)), rgb(self.ink));
        }
        ui.painter().add(m);
        if crate::logic::colour::contrast(self.ink, [255; 3]) < 3.0 {
            problem(ui, "This colour is too light: many cameras will not read it.");
        }
        ui.horizontal(|ui| {
            if main_button(ui, "Save as picture") {
                cx.save = Some(("QR code.png".into(), code.png(16, self.ink)));
            }
            if ui.button("Save as SVG").clicked() {
                cx.save = Some(("QR code.svg".into(), code.svg(self.ink).into_bytes()));
            }
        });
    }
}

#[derive(Default)]
pub struct Read(Option<Result<Vec<String>, String>>);
impl Tool for Read {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some((_, b)) = cx.file.take() {
            self.0 = Some(qr::read(&b));
        }
        if main_button(ui, "Choose a picture…") {
            cx.pick = Some(super::pictures::KINDS);
        }
        ui.weak("Or drop one here. On a phone you can also take a photo.");
        match &self.0 {
            None => {}
            Some(Err(e)) => problem(ui, e),
            Some(Ok(all)) => for t in all {
                answer(ui, cx, t);
                let web = t.starts_with("https://") || t.starts_with("http://");
                if web {
                    ui.horizontal(|ui| {
                        if ui.button("Open the link").clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(t));
                        }
                        ui.weak("Look at the address first.");
                    });
                }
            },
        }
    }
}

pub struct Passwords {
    p: chance::Password,
    many: usize,
    list: Vec<String>,
}
impl Default for Passwords {
    fn default() -> Self {
        Passwords { p: chance::Password { length: 18, upper: true, digits: true, signs: true, clear: true }, many: 5, list: vec![] }
    }
}
impl Tool for Passwords {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let old = (self.p.clone(), self.many);
        ui.add(egui::Slider::new(&mut self.p.length, 6..=64).text("letters"));
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.p.upper, "ABC");
            ui.checkbox(&mut self.p.digits, "123");
            ui.checkbox(&mut self.p.signs, "#$&");
            ui.checkbox(&mut self.p.clear, "None that look alike").on_hover_text("Leaves out l, 1, I, O and 0");
        });
        ui.add(egui::Slider::new(&mut self.many, 1..=20).text("passwords"));
        let (bits, words) = chance::strength(&self.p);
        ui.label(format!("These are {words} ({bits:.0} bits)."));
        if main_button(ui, "New ones") || self.list.is_empty() || old != (self.p.clone(), self.many) {
            self.list = (0..self.many).map(|_| chance::password(&self.p)).collect();
        }
        ui.separator();
        for (i, t) in self.list.iter().enumerate() {
            row(ui, cx, &format!("{}", i + 1), t);
        }
        ui.weak("They are made here and stored nowhere. Keep them in a password manager.");
    }
}

#[derive(Default)]
pub struct Encode {
    kind: u8,
    a: String,
    b: String,
    bad: bool,
}
impl Encode {
    fn there(&mut self) {
        self.bad = false;
        self.b = match self.kind {
            0 => codes::base64(self.a.as_bytes()),
            1 => codes::percent(&self.a),
            2 => codes::html(&self.a),
            _ => codes::hex(self.a.as_bytes()),
        };
    }
    fn back(&mut self) {
        let text = |b: Option<Vec<u8>>| b.and_then(|b| String::from_utf8(b).ok());
        let t = match self.kind {
            0 => text(codes::from_base64(&self.b)),
            1 => codes::from_percent(&self.b),
            2 => Some(codes::from_html(&self.b)),
            _ => text(codes::from_hex(&self.b)),
        };
        self.bad = t.is_none();
        self.a = t.unwrap_or_default();
    }
}
impl Tool for Encode {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let old = self.kind;
        choice(ui, &mut self.kind, &[(0, "Base64"), (1, "Web address"), (2, "HTML"), (3, "Hexadecimal")]);
        if old != self.kind {
            self.there();
        }
        ui.horizontal(|ui| {
            ui.strong("Text");
            if ui.button("Copy").on_hover_text("Copies the text").clicked() {
                cx.copy(ui.ctx(), &*self.a);
            }
        });
        if area(ui, "Text", &mut self.a, "", 7).changed() {
            self.there();
        }
        ui.horizontal(|ui| {
            ui.strong("Encoded");
            if ui.button("Copy").on_hover_text("Copies the encoded text").clicked() {
                cx.copy(ui.ctx(), &*self.b);
            }
        });
        if area(ui, "Encoded", &mut self.b, "", 7).changed() {
            self.back();
        }
        if self.bad {
            problem(ui, "This cannot be decoded into a text. Something is missing or it is another kind.");
        }
        ui.weak("This is not a secret code: everybody can turn it back.");
    }
}

#[derive(Default)]
pub struct Sums {
    text: String,
    file: Option<(String, [(&'static str, String); 5])>,
    check: String,
}
impl Tool for Sums {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some((n, b)) = cx.file.take() {
            self.file = Some((format!("{n}, {}", crate::logic::picture::size(b.len() as u64)), codes::sums(&b)));
        }
        ui.horizontal(|ui| {
            if main_button(ui, "Choose a file…") {
                cx.pick = Some(&[]);
            }
            if self.file.is_some() && ui.button("A text instead").clicked() {
                self.file = None;
            }
        });
        let sums = match &self.file {
            Some((n, s)) => {
                ui.label(n);
                s.clone()
            }
            None => {
                area(ui, "text", &mut self.text, "Or write a text", 5);
                codes::sums(self.text.as_bytes())
            }
        };
        for (n, t) in &sums {
            row(ui, cx, n, t);
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Should be");
            ui.add(egui::TextEdit::singleline(&mut self.check).hint_text("Paste the checksum from the website").desired_width(f32::INFINITY));
        });
        let c = self.check.trim().to_lowercase();
        if !c.is_empty() {
            match sums.iter().find(|s| s.1 == c) {
                Some(s) => _ = ui.label(RichText::new(format!("It is the same ({}).", s.0)).strong()),
                None => problem(ui, "It is different: the file is damaged or another one."),
            }
        }
    }
}

#[derive(Default)]
pub struct Json(String);
impl Tool for Json {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some((_, b)) = cx.file.take() {
            match String::from_utf8(b) {
                Ok(t) => self.0 = t,
                Err(_) => cx.say("This is not a text file"),
            }
        }
        egui::ScrollArea::vertical().id_salt("json").max_height(420.0).show(ui, |ui| ui.add(egui::TextEdit::multiline(&mut self.0).code_editor().hint_text("{ \"paste\": \"it here\" }").desired_rows(20).desired_width(f32::INFINITY)));
        let ok = codes::json(&self.0, true);
        ui.horizontal(|ui| {
            for (name, tidy) in [("Make it readable", true), ("Make it small", false)] {
                if ui.add_enabled(ok.is_ok(), egui::Button::new(name)).clicked() {
                    self.0 = codes::json(&self.0, tidy).unwrap_or_default();
                }
            }
            if ui.button("Copy").clicked() {
                cx.copy(ui.ctx(), &*self.0);
            }
            if ui.button("Open…").clicked() {
                cx.pick = Some(&["json", "txt"]);
            }
        });
        match ok {
            _ if self.0.trim().is_empty() => {}
            Ok(_) => _ = ui.label("There is no mistake in it."),
            Err(e) => problem(ui, &e),
        }
    }
}

#[derive(Default)]
pub struct Uuids(Vec<String>);
impl Tool for Uuids {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if main_button(ui, "New ones") || self.0.is_empty() {
            self.0 = (0..10).map(|_| chance::uuid()).collect();
        }
        for (i, u) in self.0.iter().enumerate() {
            row(ui, cx, &format!("{}", i + 1), u);
        }
        if ui.button("Copy all").clicked() {
            cx.copy(ui.ctx(), self.0.join("\n"));
        }
    }
}

pub struct Barcode(bars::Kind, String);
impl Default for Barcode {
    fn default() -> Self {
        Barcode(bars::Kind::Code128, "HEXA-2026".into())
    }
}
impl Tool for Barcode {
    fn show(&mut self, ui: &mut Ui, cx: &mut Cx) {
        choice(ui, &mut self.0, &[(bars::Kind::Code128, "Any text"), (bars::Kind::Ean, "Goods and books")]);
        let hint = if self.0 == bars::Kind::Ean { "12 or 13 digits" } else { "Letters, digits and signs" };
        ui.add(egui::TextEdit::singleline(&mut self.1).hint_text(hint).desired_width(ui.available_width().min(360.0))).named("What the barcode says");
        ui.add_space(8.0);
        let b = match bars::make(self.0, &self.1) {
            Ok(b) => b,
            Err(e) => return problem(ui, &e),
        };
        let w = ui.available_width().min(420.0);
        let (resp, p) = ui.allocate_painter(vec2(w, 130.0), egui::Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "The barcode"));
        let r = resp.rect;
        p.rect_filled(r, 4.0, egui::Color32::WHITE);
        let one = r.width() / b.wide() as f32;
        // Bars side by side are one, or thin lines would show between them.
        let mut at = 0;
        while at < b.dark.len() {
            let n = b.dark[at..].iter().take_while(|d| **d == b.dark[at]).count();
            if b.dark[at] {
                let x = r.left() + (Bars::EDGE + at) as f32 * one;
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(x, r.top() + 10.0), egui::pos2(x + n as f32 * one, r.bottom() - 26.0)), 0.0, egui::Color32::BLACK);
            }
            at += n;
        }
        let g = p.layout_no_wrap(b.text.clone(), egui::FontId::monospace(14.0), egui::Color32::BLACK);
        let size = (14.0 * (r.width() - 12.0) / g.size().x).min(14.0);
        p.text(egui::pos2(r.center().x, r.bottom() - 13.0), egui::Align2::CENTER_CENTER, &b.text, egui::FontId::monospace(size), egui::Color32::BLACK);
        ui.add_space(8.0);
        if ui.button("Save as picture").clicked() {
            cx.save = Some(("Barcode.png".into(), b.png(6)));
        }
        if self.0 == bars::Kind::Ean {
            ui.weak("To sell goods in shops, the number has to be bought from GS1. For your own use, any will do.");
        }
    }
}
