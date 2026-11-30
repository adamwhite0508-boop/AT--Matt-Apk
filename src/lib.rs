use eframe::egui;

#[derive(Clone)]
struct Msg {
    name: String,
    text: String,
}

#[derive(Default)]
struct MyApp {
    my_name: String,
    input: String,
    messages: Vec<Msg>,
    name_done: bool,
    selected_chat: String,
}

impl MyApp {
    fn bot_reply(&mut self, text: &str) -> String {
        let t = text.to_lowercase();
        if t.contains("poster") {
            "Poster Ready Hai Malik! Kal subah bhej dunga.".to_string()
        } else if t.contains("hello") || t.contains("hi") || t.contains("ka haal") {
            "Haan Malik! Ka haal ba? Sab badhiya?".to_string()
        } else if t.contains("guard") {
            "Guard ON Hai. Sab Secure Hai. Tension mat lo.".to_string()
        } else if t.contains("festival") {
            "Happy Festival! Poster bana du kya?".to_string()
        } else {
            "Samajh gaya Malik. Mai AT BRAIN hu, tumhari madad ke liye.".to_string()
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // ===== UPAR HARA HEADER =====
            egui::TopBottomPanel::top("header").show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("  AT World Matter").size(22.0).strong().color(egui::Color32::WHITE));
                });
            });

            // ===== STEP 1 - NAAM DALO =====
            if !self.name_done {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("AT World Matter me Swagat Hai").size(20.0).strong());
                    ui.add_space(10.0);
                    ui.label("Apna Naam Likho:");
                    ui.add_space(8.0);
                });
                ui.text_edit_singleline(&mut self.my_name);
                ui.add_space(12.0);
                if ui.button("Chat Shuru Karo").clicked() {
                    if !self.my_name.trim().is_empty() {
                        self.name_done = true;
                        self.messages.push(Msg { name: "AT BRAIN".to_string(), text: format!("Namaste {}! Mai AT BRAIN hu. Poster chahiye to 'Poster' likho.", self.my_name) });
                    }
                }
                return;
            }

            // ===== STEP 2 - CHAT LIST =====
            if self.selected_chat.is_empty() {
                ui.add_space(10.0);
                ui.label(egui::RichText::new("Chats").size(18.0).strong());
                ui.separator();

                let chats = vec![
                    ("AT BRAIN", "Haan Malik! Ka haal ba?"),
                    ("Poster Wala", "Poster Ready Hai"),
                    ("Guard Check", "Sab Secure Hai"),
                    ("Festival Wala", "Happy Festival!"),
                ];

                for (name, last) in chats {
                    if ui.button(format!("{} \n{}", name, last)).clicked() {
                        self.selected_chat = name.to_string();
                    }
                    ui.separator();
                }
                ui.add_space(15.0);
                ui.label(format!("Login: {}", self.my_name));
                return;
            }

            // ===== STEP 3 - ANDAR CHAT =====
            ui.horizontal(|ui| {
                if ui.button("< Back").clicked() {
                    self.selected_chat.clear();
                }
                ui.label(egui::RichText::new(format!("  {}", self.selected_chat)).size(19.0).strong());
            });
            ui.separator();

            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                for m in &self.messages {
                    let is_me = m.name == self.my_name;
                    ui.horizontal(|ui| {
                        if is_me { ui.add_space(80.0); }
                        let txt = format!("{}: {}", m.name, m.text);
                        ui.label(egui::RichText::new(txt).size(16.0));
                    });
                    ui.add_space(6.0);
                }
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.input);
                if ui.button("Bhejo").clicked() && !self.input.trim().is_empty() {
                    let user_text = self.input.clone();
                    self.messages.push(Msg { name: self.my_name.clone(), text: user_text.clone() });
                    self.input.clear();
                    let reply = self.bot_reply(&user_text);
                    let chat_name = self.selected_chat.clone();
                    self.messages.push(Msg { name: chat_name, text: reply });
                }
            });
        });
    }
}

// ===== ANDROID KE LIYE - FIXED =====
#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);
    let _ = eframe::run_native(
        "AT World Matter",
        options,
        Box::new(|_| Ok(Box::new(MyApp::default()))),
    );
}

// ===== COMPUTER / DESKTOP KE LIYE =====
#[cfg(not(target_os = "android"))]
fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        "AT World Matter",
        options,
        Box::new(|_| Ok(Box::new(MyApp::default()))),
    );
}
