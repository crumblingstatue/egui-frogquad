use egui_frogquad::EguiFrogquad;
use frogquad::FrogCx;

struct MyApp {
    efrog: EguiFrogquad,
    click_count: u32,
}

impl MyApp {
    fn new(fc: &mut FrogCx) -> Self {
        Self {
            efrog: EguiFrogquad::new(fc),
            click_count: 0,
        }
    }
}

impl frogquad::App for MyApp {
    fn update(&mut self, fc: &mut FrogCx) {
        self.efrog.ui(fc, |ui, _fc| {
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(25, 25, 50))
                .inner_margin(8.0)
                .corner_radius(4.0)
                .stroke((1.0, egui::Color32::WHITE))
                .show(ui, |ui| {
                    ui.label("Hello world!");
                    if ui.button("Click me!").clicked() {
                        self.click_count += 1;
                    }
                    if self.click_count != 0 {
                        ui.label(format!("Clicked {} times", self.click_count));
                    }
                });
        });
        self.efrog.draw(fc);
    }
}

fn main() {
    frogquad::start("Hello World", MyApp::new);
}
