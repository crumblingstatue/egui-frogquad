//! egui integration for frogquad
//!
//! ## Example
//!
//! ```no_run
//! use egui_frogquad::EguiFrogquad;
//! use frogquad::FrogCx;
//!
//! struct MyApp {
//!     efrog: EguiFrogquad,
//!     click_count: u32,
//! }
//!
//! impl MyApp {
//!     fn new(fc: &mut FrogCx) -> Self {
//!         Self {
//!             efrog: EguiFrogquad::new(fc),
//!             click_count: 0,
//!         }
//!     }
//! }
//!
//! impl frogquad::App for MyApp {
//!     fn update(&mut self, fc: &mut FrogCx) {
//!         self.efrog.ui(fc, |ui, _fc| {
//!             egui::Frame::new()
//!                 .fill(egui::Color32::from_rgb(25, 25, 50))
//!                 .inner_margin(8.0)
//!                 .corner_radius(4.0)
//!                 .stroke((1.0, egui::Color32::WHITE))
//!                 .show(ui, |ui| {
//!                     ui.label("Hello world!");
//!                     if ui.button("Click me!").clicked() {
//!                         self.click_count += 1;
//!                     }
//!                     if self.click_count != 0 {
//!                         ui.label(format!("Clicked {} times", self.click_count));
//!                     }
//!                 });
//!         });
//!         self.efrog.draw(fc);
//!     }
//! }
//!
//! fn main() {
//!     frogquad::start("Hello World", MyApp::new);
//! }
//! ```

#![warn(missing_docs)]

use frogquad::miniquad as mq;
use {frogquad::FrogCx, miniquad::EguiMq};

pub use egui;
pub use frogquad;

mod miniquad;

/// Macroquad integration for egui
pub struct EguiFrogquad {
    egui_mq: EguiMq,
    input_subscriber_id: usize,
}

impl EguiFrogquad {
    /// Create a new integration
    pub fn new(fc: &mut FrogCx) -> Self {
        Self {
            egui_mq: EguiMq::new(&mut *fc.backend),
            input_subscriber_id: frogquad::input::utils::register_input_subscriber(fc),
        }
    }
    /// Do the egui ui update
    pub fn ui<F>(&mut self, fc: &mut FrogCx, mut f: F)
    where
        F: FnMut(&mut egui::Ui, &mut FrogCx),
    {
        frogquad::input::utils::repeat_all_miniquad_input(fc, self, self.input_subscriber_id);

        self.egui_mq.run(|ui| {
            f(ui, fc);
        });
    }
    /// Draw the ui
    pub fn draw(&mut self, fc: &mut FrogCx) {
        // Ensure that macroquad's shapes are not goint to be lost, and draw them now
        fc.perform_render_passes();
        self.egui_mq.draw(&mut *fc.backend);
    }
    /// Returns the egui context
    pub fn context(&self) -> &egui::Context {
        self.egui_mq.egui_ctx()
    }
}

impl mq::EventHandler for EguiFrogquad {
    fn update(&mut self) {}

    fn draw(&mut self) {}

    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        self.egui_mq.mouse_motion_event(x, y);
    }

    fn mouse_wheel_event(&mut self, dx: f32, dy: f32) {
        self.egui_mq.mouse_wheel_event(dx, dy);
    }

    fn mouse_button_down_event(&mut self, mb: mq::MouseButton, x: f32, y: f32) {
        self.egui_mq.mouse_button_down_event(mb, x, y);
    }

    fn mouse_button_up_event(&mut self, mb: mq::MouseButton, x: f32, y: f32) {
        self.egui_mq.mouse_button_up_event(mb, x, y);
    }

    fn char_event(&mut self, character: char, _keymods: mq::KeyMods, _repeat: bool) {
        self.egui_mq.char_event(character);
    }

    fn key_down_event(&mut self, keycode: mq::KeyCode, keymods: mq::KeyMods, _repeat: bool) {
        self.egui_mq.key_down_event(keycode, keymods);
    }

    fn key_up_event(&mut self, keycode: mq::KeyCode, keymods: mq::KeyMods) {
        self.egui_mq.key_up_event(keycode, keymods);
    }
}
