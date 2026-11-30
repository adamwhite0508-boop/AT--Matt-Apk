use eframe::egui;

#[derive(Clone, PartialEq)]
enum Tab { Chats, Updates, Ads, Calls }
#[derive(Clone, PartialEq)]
enum Screen { Login, Main, Settings }

#[derive(Clone)]
struct Msg { name: String, text: String }

#[derive(Default)]
struct MyApp {
    mobile: String,
    my_name: String,
    input: String,
    search: String,
    show_search: bool,
    show_menu: bool,
    messages: Vec<Msg>,
    screen: Screen,
    selected_chat: String,
    tab: Tab,
    guard_on: bool,
    dark_mode: bool,
    notifications: bool,
}

impl Default for Screen { fn default() -> Self { Screen::Login } }
impl Default for Tab { fn default() -> Self { Tab::Chats } }

impl MyApp {
    fn login_done(&mut self) {
        if self.my_name.trim().is_empty() { self.my_name = "Malik".to_string(); }
        self.screen = Screen::Main;
        self.messages.push(Msg { name: "AT BRAIN".to_string(), text: format!("Namaste {}! AT World Matter me Swagat Hai.", self.my_name) });
    }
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
        // ===== LOGIN SCREEN =====
        if self.screen == Screen::Login {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    egui::Frame::new().fill(egui::Color32::from_rgb(255, 193, 7)).corner_radius(16.0).show(ui, |ui| {
                        ui.label(egui::RichText::new(" AT ").size(48.0).strong().color(egui::Color32::BLACK));
                    });
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("AT World Matter").size(24.0).strong());
                    ui.label("Poster | Festival | Guard | Chat");
                });
                ui.add_space(25.0);
                ui.label("Mobile Number:");
                ui.text_edit_singleline(&mut self.mobile);
                ui.add_space(8.0);
                ui.label("Apna Naam:");
                ui.text_edit_singleline(&mut self.my_name);
                ui.add_space(15.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Login with Mobile")).clicked() {
                    self.login_done();
                }
                ui.add_space(8.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Skip - Bina Login Ke Jao")).clicked() {
                    self.login_done();
                }
                ui.add_space(10.0);
                ui.label("Skip karne par bhi sab feature chalega.");
            });
            return;
        }

        // ===== SETTINGS SCREEN =====
        if self.screen == Screen::Settings {
            egui::TopBottomPanel::top("set_top").show(ctx, |ui| {
                ui.add_space(28.0);
                ui.horizontal(|ui| {
                    if ui.button("< Back").clicked() { self.screen = Screen::Main; }
                    ui.label(egui::RichText::new("  Settings").size(20.0).strong());
                });
                ui.add_space(6.0);
            });
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(10.0);
                ui.label(egui::RichText::new(format!("Profile: {} - {}", self.my_name, self.mobile)).size(16.0).strong());
                ui.separator();
                ui.checkbox(&mut self.guard_on, "AT Guard ON / OFF - Sab Secure Rakho");
                ui.checkbox(&mut self.notifications, "Notifications ON");
                ui.checkbox(&mut self.dark_mode, "Dark Mode");
                ui.separator();
                if ui.button("Poster Banwao - Order Karo").clicked() { self.screen = Screen::Main; self.tab = Tab::Ads; }
                if ui.button("Festival Offer Dekho - 50% OFF").clicked() { self.screen = Screen::Main; self.tab = Tab::Ads; }
                if ui.button("Help - AT BRAIN Se Baat Karo").clicked() { self.screen = Screen::Main; self.selected_chat = "AT BRAIN".to_string(); }
                ui.separator();
                ui.label("About: AT World Matter v1.0 - Made for Malik");
                ui.label("Version 1.0 | Lucknow, UP");
                ui.add_space(15.0);
                if ui.button("Logout").clicked() { self.screen = Screen::Login; self.mobile.clear(); self.selected_chat.clear(); }
            });
            return;
        }

        // ===== MAIN HEADER - Search + 3 Dot =====
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(28.0);
            ui.horizontal(|ui| {
                egui::Frame::new().fill(egui::Color32::from_rgb(255, 193, 7)).corner_radius(8.0).show(ui, |ui| {
                    ui.label(egui::RichText::new(" AT ").size(24.0).strong().color(egui::Color32::BLACK));
                });
                ui.add_space(6.0);
                ui.label(egui::RichText::new("AT World Matter").size(19.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("...").clicked() { self.show_menu = !self.show_menu; }
                    if ui.button("Search").clicked() { self.show_search = !self.show_search; }
                });
            });
            if self.show_search {
                ui.add_space(5.0);
                ui.text_edit_singleline(&mut self.search);
            }
            if self.show_menu {
                ui.separator();
                if ui.button("Settings").clicked() { self.screen = Screen::Settings; self.show_menu = false; }
                if ui.button("Profile").clicked() { self.screen = Screen::Settings; self.show_menu = false; }
                if ui.button("New Chat").clicked() { self.selected_chat.clear(); self.show_menu = false; }
                if ui.button("Logout").clicked() { self.screen = Screen::Login; self.show_menu = false; }
            }
            ui.add_space(4.0);
        });

        // ===== CHAT INPUT =====
        if !self.selected_chat.is_empty() {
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

        // ===== BOTTOM NAV =====
        if self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("bottom_nav").show(ctx, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 10.0) / 4.0;
                    if ui.add_sized([w, 44.0], egui::Button::new("Chats")).clicked() { self.tab = Tab::Chats; }
                    if ui.add_sized([w, 44.0], egui::Button::new("Updates")).clicked() { self.tab = Tab::Updates; }
                    if ui.add_sized([w, 44.0], egui::Button::new("Ads")).clicked() { self.tab = Tab::Ads; }
                    if ui.add_sized([w, 44.0], egui::Button::new("Calls")).clicked() { self.tab = Tab::Calls; }
                });
                ui.add_space(18.0);
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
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
                    egui::Frame::new().fill(egui::Color32::from_rgb(255, 193, 7)).corner_radius(12.0).show(ui, |ui| {
                        ui.add_space(8.0);
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("FESTIVAL OFFER - 50% OFF").size(18.0).strong().color(egui::Color32::BLACK));
                            ui.label(egui::RichText::new("Best Poster Yahi Milega - Order Karo!").size(14.0).color(egui::Color32::BLACK));
                        });
                        ui.add_space(8.0);
                    });
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Chats").size(18.0).strong());
                    ui.separator();
                    let chats = vec![("AT BRAIN","Haan Malik! Ka haal ba?"),("Poster Wala","Poster Ready Hai"),("Guard Check","Sab Secure Hai"),("Festival Wala","Happy Festival!")];
                    for (name, last) in chats {
                        if !self.search.is_empty() && !name.to_lowercase().contains(&self.search.to_lowercase()) { continue; }
                        if ui.button(format!("{} \n{}", name, last)).clicked() { self.selected_chat = name.to_string(); }
                        ui.separator();
                    }
                },
                Tab::Updates => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Updates").size(18.0).strong());
                    ui.separator();
                    ui.label("AT BRAIN ka Status: Naya Poster Aa Gaya!");
                    ui.add_space(10.0);
                    ui.label("Festival Wala Status: Happy Festival!");
                },
                Tab::Ads => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Ads").size(18.0).strong());
                    ui.separator();
                    ui.label("AD: AT World Matter - Best Poster Yahi Milega!");
                    ui.add_space(10.0);
                    ui.label("AD: Festival Offer - 50% Off Poster Pe");
                },
                Tab::Calls => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Calls").size(18.0).strong());
                    ui.separator();
                    ui.label("AT BRAIN - Aaj, Missed Call");
                    ui.add_space(8.0);
                    ui.label("Poster Wala - Kal, Outgoing Call");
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
