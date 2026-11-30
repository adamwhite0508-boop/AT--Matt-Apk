use eframe::egui;

#[derive(Default)]
pub struct MyApp {
    icon: Option<egui::TextureHandle>,
    name: String,
    msg: String,
}

fn load_image(cc: &eframe::CreationContext<'_>, bytes: &[u8], name: &str) -> Option<egui::TextureHandle> {
    if let Ok(img) = image::load_from_memory(bytes) {
        let size = [img.width() as usize, img.height() as usize];
        let rgba = img.to_rgba8();
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_flat_samples().as_slice());
        return Some(cc.egui_ctx.load_texture(name, color_image, Default::default()));
    }
    None
}

impl MyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            icon: load_image(cc, include_bytes!("../assets/icon.png"), "icon"),
            ..Default::default()
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // Scroll - taaki neeche wala button kate nahi
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| {
                    ui.heading("AT World Matter");
                    ui.label("WASM + RAKSHAK + SECURE");
                    ui.add_space(10.0);

                    if let Some(tex) = &self.icon {
                        let size = tex.size_vec2();
                        let max_w = 170.0;
                        let scale = max_w / size.x;
                        let show_size = egui::vec2(max_w, size.y * scale);
                        ui.add(egui::Image::new((tex.id(), show_size)));
                    } else {
                        ui.label("Icon load nahi hua");
                    }

                    ui.add_space(15.0);
                    ui.label("Apna Naam Likho:");
                    ui.text_edit_singleline(&mut self.name);
                    if ui.button("Welcome Click").clicked() {
                        self.msg = format!("Welcome {} Ji!", self.name);
                    }
                    ui.colored_label(egui::Color32::GREEN, &self.msg);
                    ui.add_space(10.0);

                    if ui.button("🧠 AT BRAIN").clicked() { self.msg = "AT BRAIN: Haan Malik! Ka haal ba?".to_string(); }
                    if ui.button("🖼️ Poster").clicked() { self.msg = "Poster Ready!".to_string(); }
                    if ui.button("🛡️ Guard Check").clicked() { self.msg = "✅ Guard ON - Sab Sahi Hai".to_string(); }
                    if ui.button("🎉 Festival").clicked() { self.msg = "Happy Festival Poster Ready!".to_string(); }
                });
            });
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "AT World Matter",
        options,
        Box::new(|cc| Ok(Box::new(MyApp::new(cc)))),
    );
}

#[cfg(not(target_os = "android"))]
fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        "AT World Matter",
        options,
        Box::new(|cc| Ok(Box::new(MyApp::new(cc)))),
    );
}
