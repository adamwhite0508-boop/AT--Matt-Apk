use eframe::egui;

#[derive(Clone, PartialEq)]
enum Tab { Chats, Updates, Ads, Calls, Contacts }

#[derive(Clone)]
struct Msg { name: String, text: String }

#[derive(Default)]
struct MyApp {
    my_name: String,
    input: String,
    messages: Vec<Msg>,
    name_done: bool,
    selected_chat: String,
    tab: Tab,
}

impl Default for Tab { fn default() -> Self { Tab::Chats } }

impl MyApp {
    fn bot_reply(&mut self, text: &str) -> String {
        let t = text.to_lowercase();
        if t.contains("poster") { "Poster Ready Hai Malik! Kal subah bhej dunga.".to_string() }
        else if t.contains("hello") || t.contains("hi") { "Haan Malik! Ka haal ba?".to_string() }
        else if t.contains("guard") { "Guard ON Hai. Sab Secure Hai.".to_string() }
        else { "Samajh gaya Malik. Mai AT BRAIN hu.".to_string() }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // ===== LOGO + HEADER =====
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("  🅰️  ").size(32.0));
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("AT World Matter").size(22.0).strong().color(egui::Color32::WHITE));
                    ui.label(egui::RichText::new("Poster • Festival • Guard").size(12.0).color(egui::Color32::LIGHT_GRAY));
                });
            });
            ui.add_space(8.0);
        });

        if self.name_done && !self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("input_bar").show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let avail = ui.available_width() - 75.0;
                    ui.add_sized([avail, 32.0], egui::TextEdit::singleline(&mut self.input).hint_text("Yahan likho..."));
                    if ui.add_sized([65.0, 32.0], egui::Button::new("Bhejo")).clicked() && !self.input.trim().is_empty() {
                        let txt = self.input.clone();
                        self.messages.push(Msg { name: self.my_name.clone(), text: txt.clone() });
                        self.input.clear();
                        let reply = self.bot_reply(&txt);
                        let cn = self.selected_chat.clone();
                        self.messages.push(Msg { name: cn, text: reply });
                    }
                });
                ui.add_space(22.0);
            });
        }

        if self.name_done && self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("bottom_nav").show(ctx, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 10.0) / 5.0;
                    if ui.add_sized([w, 42.0], egui::Button::new("💬\nChats")).clicked() { self.tab = Tab::Chats; }
                    if ui.add_sized([w, 42.0], egui::Button::new("🔄\nUpdates")).clicked() { self.tab = Tab::Updates; }
                    if ui.add_sized([w, 42.0], egui::Button::new("📢\nAds")).clicked() { self.tab = Tab::Ads; }
                    if ui.add_sized([w, 42.0], egui::Button::new("📞\nCalls")).clicked() { self.tab = Tab::Calls; }
                    if ui.add_sized([w, 42.0], egui::Button::new("👤\nContacts")).clicked() { self.tab = Tab::Contacts; }
                });
                ui.add_space(18.0);
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if !self.name_done {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("🅰️").size(50.0));
                    ui.label(egui::RichText::new("AT World Matter me Swagat Hai").size(20.0).strong());
                    ui.add_space(10.0);
                    ui.label("Apna Naam Likho:");
                });
                ui.add_space(8.0);
                ui.text_edit_singleline(&mut self.my_name);
                ui.add_space(12.0);
                if ui.button("Chat Shuru Karo").clicked() {
                    if !self.my_name.trim().is_empty() {
                        self.name_done = true;
                        self.messages.push(Msg { name: "AT BRAIN".to_string(), text: format!("Namaste {}! Mai AT BRAIN hu.", self.my_name) });
                    }
                }
                return;
            }
            if !self.selected_chat.is_empty() {
                ui.horizontal(|ui| {
                    if ui.button("< Back").clicked() { self.selected_chat.clear(); }
                    ui.label(egui::RichText::new(format!("  {}", self.selected_chat)).size(19.0).strong());
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for m in &self.messages {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(format!("{}: {}", m.name, m.text)).size(16.0));
                    }
                });
                return;
            }
            match self.tab {
                Tab::Chats => {
                    // ===== BANNER =====
                    egui::Frame::new().fill(egui::Color32::from_rgb(255, 193, 7)).corner_radius(12.0).show(ui, |ui| {
                        ui.add_space(8.0);
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("🎉 FESTIVAL OFFER - 50% OFF 🎉").size(18.0).strong().color(egui::Color32::BLACK));
                            ui.label(egui::RichText::new("Best Poster Yahi Milega - Order Karo!").size(14.0).color(egui::Color32::BLACK));
                        });
                        ui.add_space(8.0);
                    });
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Chats").size(18.0).strong());
                    ui.separator();
                    for (name, last) in vec![("AT BRAIN","Haan Malik! Ka haal ba?"),("Poster Wala","Poster Ready Hai"),("Guard Check","Sab Secure Hai"),("Festival Wala","Happy Festival!")] {
                        if ui.button(format!("{} \n{}", name, last)).clicked() { self.selected_chat = name.to_string(); }
                        ui.separator();
                    }
                },
                Tab::Updates => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Updates").size(18.0).strong());
                    ui.separator();
                    ui.label("📸 AT BRAIN ka Status: Naya Poster Aa Gaya!");
                    ui.add_space(10.0);
                    ui.label("📸 Festival Wala Status: Happy Festival!");
                },
                Tab::Ads => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Ads").size(18.0).strong());
                    ui.separator();
                    ui.label("📢 AD: AT World Matter - Best Poster Yahi Milega!");
                    ui.add_space(10.0);
                    ui.label("📢 AD: Festival Offer - 50% Off Poster Pe");
                },
                Tab::Calls => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Calls").size(18.0).strong());
                    ui.separator();
                    ui.label("📞 AT BRAIN - Aaj, Missed Call");
                    ui.add_space(8.0);
                    ui.label("📞 Poster Wala - Kal, Outgoing Call");
                },
                Tab::Contacts => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Contacts").size(18.0).strong());
                    ui.separator();
                    for name in vec!["AT BRAIN","Poster Wala","Guard Check","Festival Wala","AT World Matter Office"] {
                        ui.label(egui::RichText::new(format!("👤 {}", name)).size(17.0).strong());
                        if ui.button(format!("Chat karo - {}", name)).clicked() { self.selected_chat = name.to_string(); }
                        ui.separator();
                    }
                },
            }
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_| Ok(Box::new(MyApp::default()))));
}
#[cfg(not(target_os = "android"))]
fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_| Ok(Box::new(MyApp::default()))));
}
