//! The web version, also inside the Android app.

use crate::{motion, ui::App};
use eframe::egui;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/web/bridge.js")]
extern "C" {
    pub fn less_motion() -> bool;
    fn get_setting(key: &str) -> Option<String>;
    fn set_setting(key: &str, value: &str);
    fn pick_file(kinds: &str, done: JsValue);
    pub fn download(name: &str, bytes: &[u8]);
    pub fn can_back(on: bool);
    fn sound_open(fill: &JsValue) -> bool;
}
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = hexatoolsReady)]
    fn ready();
    #[wasm_bindgen(js_name = hexatoolsFailed)]
    fn failed(why: &str);
}
type Named = (String, Vec<u8>);
thread_local! {
    static INBOX: RefCell<Option<Named>> = const { RefCell::new(None) };
    static FILL: RefCell<Option<JsValue>> = const { RefCell::new(None) };
}

pub fn pick(ctx: &egui::Context, kinds: &[&str]) {
    let ctx = ctx.clone();
    let k = kinds.iter().map(|k| format!(".{k}")).collect::<Vec<_>>().join(",");
    // Phones offer the camera only for pictures in general.
    let k = if kinds.contains(&"png") { "image/*".into() } else { k };
    pick_file(&k, Closure::once_into_js(move |name: String, bytes: Vec<u8>| {
        INBOX.set(Some((name, bytes)));
        ctx.request_repaint();
    }));
}
pub fn arrived(ctx: &egui::Context) -> Option<Named> {
    if let Some(f) = ctx.input(|i| i.raw.dropped_files.first().cloned()) {
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let name = f.path().to_string_lossy().to_string();
            if let Ok(b) = f.bytes_async().await {
                INBOX.set(Some((name, b)));
                ctx.request_repaint();
            }
        });
    }
    INBOX.take()
}

/// Lets the browser ask for sound whenever it needs some.
pub fn sound(fill: impl Fn(&mut [f32], f64) + 'static) -> bool {
    FILL.with_borrow_mut(|f| {
        let f = f.get_or_insert_with(|| Closure::<dyn Fn(u32, f64) -> Vec<f32>>::new(move |n: u32, rate: f64| {
            let mut v = vec![0.0; n as usize];
            fill(&mut v, rate);
            v
        }).into_js_value());
        sound_open(f)
    })
}

pub fn start() {
    motion::detect();
    wasm_bindgen_futures::spawn_local(async {
        let saved = get_setting("hexatools");
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("app"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("the page has a canvas");
        let r = eframe::WebRunner::new()
            .start(canvas, eframe::WebOptions::default(), Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx, saved.as_deref(), Some(Box::new(|t: &str| set_setting("hexatools", t))))))))
            .await;
        match r {
            Ok(()) => ready(),
            Err(e) => {
                web_sys::console::error_1(&e);
                failed("HexaTools cannot draw here. It needs WebGPU or WebGL 2; turn on hardware acceleration in the browser's settings.");
            }
        }
    });
}
