//! HexaTools: many small helpers in one app.

#[cfg(not(target_arch = "wasm32"))]
pub mod gpu;
pub mod logic;
pub mod motion;
pub mod sound;
pub mod tools;
pub mod ui;
#[cfg(target_arch = "wasm32")]
pub mod web;
