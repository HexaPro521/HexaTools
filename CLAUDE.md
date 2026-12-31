# HexaTools

HexaTools is a box of small tools for Windows, Linux, Android and the browser, written in Rust with egui/eframe.
It is one of the Hexa apps, which look and work alike. `README.md` says what it can do.

## Code
- `logic/`: what the tools work out, without a window, with tests beside it. `files.rs` changes files and is only for computers.
- `tools/mod.rs`: the table of all tools, `Cx` (what a tool gets from the app) and pieces that many tools share. Each group has a file.
- `sound.rs`: all sounds, worked out in one place. The bell of a timer is counted there, so that it rings in a hidden page too.
- `ui.rs`: the window. `desktop.rs` starts it on a computer, `web.rs` with `web/bridge.js` in the browser and Android.

## A new tool
Write what it works out in `logic/` with a test, its screen as a `Tool`, and one line in the table. `tests/ui.rs` opens every tool of
the table by itself, wide and at 390 x 844, and fails if something has no name or sticks out.

## Rules
- Nothing goes to the internet, and nothing a user types is stored, except the counters, clocks, favourites, the ruler, the shopping list, the habits and the days of the countdown.
- Chance for passwords comes only from `getrandom`.
- Tools never delete: `Find doubles` moves to the recycle bin after a question, compares again first, and always leaves one.
  `Rename` can be undone and never writes over a file.
- Use only signs that Inter or Hack have; browsers and phones have no others.
- The look comes from `vendor/hexa-ui`, a copy of the shared `Software\Shared\hexa-ui`. Never edit the copy: change the
  shared one and run `Software\Shared\sync.ps1`. Without that folder, leave the shared look as it is and say so.
- For colours use `hexa_ui::Palette` or this app's own theme constants. Dark is the default and greys stay neutral.
- It must work on phones: below 620 points (`hexa_ui::narrow`) nothing may stick out, everything works by touch, and the
  `phone` test stays green.
- The Android app is its website in a small shell (`Software\Shared\android`); `release.ps1 -For android` makes it.
- Releases and the website are made only with `Software\release.ps1`. Raise the version in `Cargo.toml` first.
- Commit every finished change once its tests pass. Push and publish only when asked.
- The `target` folder holds only build output.
- The code is public, under 0BSD (`LICENSE`): commit no private data, addresses or keys. After changing a library or font, run
  `python -X utf8 Shared/licence/make.py <App>` in the `Software` folder, which renews `THIRD-PARTY.txt`.
- On the web, eframe draws with `glow` (see `Cargo.toml`), not wgpu, whose WebGL drawing stays empty in Safari on the iPhone simulator.
