use {
    egui_frogquad::EguiFrogquad,
    egui_frogquad::egui,
    egui_system_font_frog::SystemFontProvider,
    frogquad::{Camera2D, Color, FrogCx, glam::vec2, miniquad::conf::Conf},
    std::sync::Arc,
};

fn window_conf() -> Conf {
    Conf {
        window_title: "egui with frogquad".to_owned(),
        high_dpi: true,
        ..Default::default()
    }
}

fn draw_primitives(fc: &mut FrogCx) {
    fc.draw_line(-0.4, 0.4, -0.8, 0.9, 0.05, Color::BLUE);
    fc.draw_rectangle(-0.1, 0.1, 0.2, 0.2, Color::GREEN);
    fc.draw_circle(0., 0., 0.1, Color::YELLOW);
}

struct EguiDemoApp {
    efrog: EguiFrogquad,
    show_egui_demo_windows: bool,
    egui_demo_windows: egui_demo_lib::DemoWindows,
    draw_primitives_after_egui: bool,
    pixels_per_point: Option<f32>,
    cursor_grabbed: bool,
}

impl EguiDemoApp {
    fn new(fc: &mut FrogCx) -> Self {
        let show_egui_demo_windows = false;
        let egui_demo_windows = egui_demo_lib::DemoWindows::default();
        let draw_primitives_after_egui = false;

        let pixels_per_point: Option<f32> = None;
        let efrog = EguiFrogquad::new(fc);
        efrog
            .context()
            .add_font_provider(Arc::new(SystemFontProvider::new()));
        Self {
            show_egui_demo_windows,
            egui_demo_windows,
            draw_primitives_after_egui,
            pixels_per_point,
            efrog,
            cursor_grabbed: false,
        }
    }
}

impl frogquad::App for EguiDemoApp {
    fn update(&mut self, fc: &mut frogquad::FrogCx) {
        fc.clear_background(Color::WHITE);

        self.efrog.ui(fc, |ui, fc| {
            if self.pixels_per_point.is_none() {
                self.pixels_per_point = Some(ui.pixels_per_point());
            }

            if self.show_egui_demo_windows {
                self.egui_demo_windows.ui(ui);
            }

            egui::Window::new("egui ❤️ frogquad").show(ui, |ui| {
                ui.checkbox(&mut self.show_egui_demo_windows, "Show egui demo windows");
                ui.checkbox(
                    &mut self.draw_primitives_after_egui,
                    "Draw frogquad primitives after egui",
                );

                let response = ui.add(
                    egui::Slider::new(self.pixels_per_point.as_mut().unwrap(), 0.75..=3.0)
                        .logarithmic(true),
                );

                // Don't change scale while dragging the slider
                if response.drag_stopped() {
                    ui.set_pixels_per_point(self.pixels_per_point.unwrap());
                }

                // Demonstrate being able to interact with frogquad from inside the ui closure
                if ui
                    .checkbox(&mut self.cursor_grabbed, "Cursor grab")
                    .clicked()
                {
                    fc.set_cursor_grab(self.cursor_grabbed);
                }
            });
        });

        fc.set_camera(&Camera2D {
            zoom: vec2(1., -fc.screen_width() / fc.screen_height()),
            ..Default::default()
        });

        if !self.draw_primitives_after_egui {
            draw_primitives(fc);
        }
        self.efrog.draw(fc);
        if self.draw_primitives_after_egui {
            draw_primitives(fc);
        }
    }
}

fn main() {
    frogquad::start(window_conf(), EguiDemoApp::new);
}
