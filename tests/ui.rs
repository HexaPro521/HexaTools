//! Uses the real window off-screen.

use eframe::egui::{self, Key, vec2};
use egui_kittest::{Harness, kittest::{NodeT, Queryable}};
use eframe::egui::accesskit::Role as R;
use hexatools::{tools, ui::App};

fn window(size: egui::Vec2) -> Harness<'static, App> {
    // SAFETY: set to the same value before any sound could be asked for.
    unsafe { std::env::set_var("HEXATOOLS_SILENT", "1") };
    let mut h = Harness::builder().with_size(size).with_max_steps(40).with_step_dt(0.5).build_eframe(|cc| App::new(&cc.egui_ctx, None, None));
    h.run_ok();
    h
}
fn shot(h: &mut Harness<App>, name: &str) {
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp/shots");
    std::fs::create_dir_all(&d).unwrap();
    if let Ok(i) = h.render() {
        i.save(d.join(format!("{name}.png"))).unwrap();
    }
}
fn picture() -> Vec<u8> {
    let c = hexatools::logic::qr::make("https://example.com", false).unwrap();
    c.png(8, [180, 40, 20])
}

/// Every tool draws, takes a file, and nothing sticks out on a phone.
fn all_at(size: egui::Vec2, name: &str, part: usize) {
    let mut h = window(size);
    for (i, e) in tools::ALL.iter().enumerate().filter(|x| x.0 % 2 == part) {
        h.state_mut().go(e.id);
        h.run_ok();
        h.state_mut().arrive("a.png".into(), picture());
        h.run_ok();
        let w = size.x;
        let out: Vec<String> = h.root().children_recursive().filter(|n| matches!(n.accesskit_node().role(), R::Button | R::TextInput | R::SpinButton | R::ComboBox | R::Slider | R::CheckBox | R::MultilineTextInput)).filter(|n| n.rect().right() > w + 1.0 && n.rect().width() > 0.0).map(|n| format!("{:?} {:?}", n.accesskit_node().label(), n.rect())).collect();
        assert!(out.is_empty(), "{}: {out:?}", e.id);
        shot(&mut h, &format!("{name}-{i:02}-{}", e.id));
        h.key_press(Key::Escape);
        h.run_ok();
    }
}
#[test]
fn every_tool_1() {
    all_at(vec2(1000.0, 760.0), "wide", 0);
}
#[test]
fn every_tool_2() {
    all_at(vec2(1000.0, 760.0), "wide", 1);
}
#[test]
fn every_tool_on_a_phone_1() {
    all_at(vec2(390.0, 844.0), "phone", 0);
}
#[test]
fn every_tool_on_a_phone_2() {
    all_at(vec2(390.0, 844.0), "phone", 1);
}

#[test]
fn search_and_calculate() {
    let mut h = window(vec2(1000.0, 760.0));
    shot(&mut h, "start");
    h.event(egui::Event::Text("fahrenheit".into()));
    h.run_ok();
    h.key_press(Key::Enter);
    h.run_ok();
    assert_eq!(h.state().open.map(|e| e.id), Some("units"));
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::K);
    h.run_ok();
    assert!(h.state().open.is_none());
    h.get_by_label("Calculator").click();
    h.run_ok();
    h.run_ok();
    h.event(egui::Event::Text("200+10%".into()));
    h.run_ok();
    h.key_press(Key::Enter);
    h.run_ok();
    h.event(egui::Event::Text("ans*2".into()));
    h.run_ok();
    h.key_press(Key::Enter);
    h.run_ok();
    assert!(h.query_all_by_label("440").count() >= 1);
    // With the buttons too.
    for k in ["7", "×", "6", "="] {
        h.get_by_label(k).click();
        h.run_ok();
    }
    assert!(h.query_all_by_label("42").count() >= 1);
    shot(&mut h, "calculator");
    h.get_by_label("Favourite").click();
    h.run_ok();
    assert_eq!(h.state().settings.favourites, ["calc"]);
    assert_eq!(h.state().settings.recent, ["calc", "units"]);
}

#[test]
fn a_timer_goes_on_behind_other_tools() {
    let mut h = window(vec2(390.0, 844.0));
    h.state_mut().go("timer");
    h.run_ok();
    h.get_by_label("1 min").click();
    h.step();
    h.state_mut().go("coin");
    for _ in 0..100 {
        h.step();
    }
    assert!(h.state().cx.toast.is_none());
    for _ in 0..30 {
        h.step();
    }
    assert!(h.state().cx.toast.as_ref().is_some_and(|t| t.0.contains("done")));
    h.state_mut().go("timer");
    h.step();
    h.step();
    shot(&mut h, "timer-done");
    h.get_by_label("OK").click();
    h.step();
    h.step();
    assert!(h.query_by_label("Again").is_none());
}

#[test]
fn a_qr_code_can_be_saved_and_read() {
    let mut h = window(vec2(1000.0, 760.0));
    h.state_mut().go("readqr");
    h.state_mut().arrive("code.png".into(), picture());
    h.run_ok();
    assert!(h.query_all_by_label("https://example.com").count() > 0);
    h.state_mut().go("resize");
    h.state_mut().arrive("code.png".into(), picture());
    h.run_ok();
    h.get_by_label("50 %").click();
    h.run_ok();
    assert!(h.query_by_label("Save…").is_some());
}

#[test]
fn names_find_tools() {
    for (t, id) in [("celsius", "units"), ("wifi", "qr"), ("pomodoro", "focus"), ("bpm", "metronome"), ("same content", "doubles"), ("dead pixel", "screen"), ("roman", "bases")] {
        assert_eq!(tools::search(t).first().map(|e| e.id), Some(id), "{t}");
    }
    let mut ids: Vec<_> = tools::ALL.iter().map(|e| e.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), tools::ALL.len());
    assert!(tools::ALL.iter().all(|e| tools::groups().any(|g| g == e.group)));
}

#[test]
fn lists_stay_and_the_wheel_stops() {
    let mut h = window(vec2(390.0, 844.0));
    h.state_mut().go("shopping");
    h.run_ok();
    let f = h.get_by_role(R::TextInput);
    f.focus();
    f.type_text("Milk, bread");
    h.run_ok();
    h.get_by_label("Add").click();
    h.run_ok();
    h.get_by_label("Milk").click();
    h.run_ok();
    shot(&mut h, "list");
    h.state_mut().go("fraction");
    h.run_ok();
    h.state_mut().go("shopping");
    h.run_ok();
    h.get_by_label("bread");
    h.get_by_label("Remove what is ticked").click();
    h.run_ok();
    assert!(h.query_by_label("Milk").is_none() && h.query_by_label("bread").is_some());

    h.state_mut().go("wheel");
    h.run_steps(2);
    h.get_by_label("Spin").click();
    h.run_steps(6);
    assert!(h.query_by_label("Copy").is_none());
    shot(&mut h, "wheel-turning");
    // More than four seconds of pictures.
    h.run_steps(300);
    h.get_by_label("Copy");
    shot(&mut h, "wheel-done");
}

#[test]
fn habits_are_ticked_off() {
    let mut h = window(vec2(390.0, 844.0));
    h.state_mut().go("habits");
    h.run_ok();
    let f = h.get_by_role(R::TextInput);
    f.focus();
    f.type_text("Read");
    h.run_ok();
    h.get_by_label("Add").click();
    h.run_ok();
    let day = |back: i64| format!("Read, {}", hexatools::logic::dates::long(hexatools::logic::dates::today() - chrono::Duration::days(back)));
    h.get_by_label(&day(0)).click();
    h.run_ok();
    h.get_by_label("1 in a row, longest 1, 1 in all");
    // A week earlier, and back.
    h.get_by_label("The week before").click();
    h.run_ok();
    h.get_by_label("Last week");
    h.get_by_label(&day(7)).click();
    h.run_ok();
    h.get_by_label("1 in a row, longest 1, 2 in all");
    h.get_by_label("The next week").click();
    h.run_ok();
    shot(&mut h, "habits");
    h.state_mut().go("barcode");
    h.run_ok();
    shot(&mut h, "barcode");
    h.state_mut().go("habits");
    h.run_ok();
    h.get_by_label("Remove…").click();
    h.run_ok();
    h.get_by_label("Remove").click();
    h.run_ok();
    assert!(h.query_by_label(&day(0)).is_none());
}
