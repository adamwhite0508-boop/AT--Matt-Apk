use eframe::egui;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
enum Tab { Chats, Updates, Ads, Calls }
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
enum Screen { Login, Main, Settings }

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Msg { name: String, text: String }

#[derive(serde::Serialize, serde::Deserialize)]
struct MyApp {
    mobile: String, my_name: String, input: String, search: String,
    show_search: bool, show_menu: bool, messages: Vec<Msg>,
    screen: Screen, selected_chat: String, tab: Tab,
    guard_on: bool, dark_mode: bool, notifications: bool,
    call_msg: String, status_msg: String, otp: String,
    otp_sent: bool, otp_code: String, poster_ordered: String,
    call_number: String, new_status: String,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            mobile: String::new(), my_name: String::new(), input: String::new(),
            search: String::new(), show_search: false, show_menu: false,
            messages: vec![
                Msg{name:"AT BRAIN".to_string(), text:"Namaste Malik! AT World Matter me Swagat Hai.".to_string()},
                Msg{name:"Poster Wala".to_string(), text:"Poster Ready Hai, Ads me dekho.".to_string()},
                Msg{name:"Guard Check".to_string(), text:"Sab Secure Hai.".to_string()},
            ],
            screen: Screen::Login, selected_chat: String::new(), tab: Tab::Chats,
            guard_on: true, dark_mode: false, notifications: true,
            call_msg: String::new(), status_msg: "AT World Matter - Malik is here!".to_string(),
            otp: String::new(), otp_sent: false, otp_code: "1234".to_string(),
            poster_ordered: String::new(), call_number: String::new(), new_status: String::new(),
        }
    }
}
impl Default for Screen { fn default() -> Self { Screen::Login } }
impl Default for Tab { fn default() -> Self { Tab::Chats } }

impl MyApp {
    fn login_done(&mut self) {
        if self.my_name.trim().is_empty() { self.my_name = "Malik".to_string(); }
        self.screen = Screen::Main;
    }
    fn bot_reply(&mut self, text: &str) -> String {
        let t = text.to_lowercase();
        if t.contains("poster") { "Poster Ready Hai Malik! Ads me 3 Poster Hai - Festival, Birthday, Business. Kaunsa chahiye?".to_string() }
        else if t.contains("hello") || t.contains("hi") || t.contains("ka haal") { "Haan Malik! Ka haal ba? Sab badhiya!".to_string() }
        else if t.contains("guard") { "Guard ON Hai Malik. Tumhara App 100% Secure Hai.".to_string() }
        else if t.contains("festival") { "Festival Poster 50% OFF me hai! Ads me Order Karo.".to_string() }
        else if t.contains("group") { "AT Family Group me sab hai!".to_string() }
        else { "Samajh gaya Malik. Mai AT BRAIN hu, tumhari madad ke liye.".to_string() }
    }
}

impl eframe::App for MyApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if !self.selected_chat.is_empty() { self.selected_chat.clear(); }
            else if self.screen == Screen::Settings { self.screen = Screen::Main; }
            else if self.tab != Tab::Chats { self.tab = Tab::Chats; }
        }
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(0, 119, 182);
        visuals.window_fill = egui::Color32::from_rgb(0, 119, 182);
        visuals.override_text_color = Some(egui::Color32::WHITE);
        ctx.set_visuals(visuals);

        // ============ LOGIN ============
        if self.screen == Screen::Login {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(" AT ").size(48.0).strong().color(egui::Color32::BLACK));
                    ui.label(egui::RichText::new("AT World Matter").size(24.0).strong());
                    ui.label(egui::RichText::new("Poster | Festival | Guard | Chat | Status | Group"));
                });
                ui.add_space(25.0);
                ui.label("Mobile Number:");
                ui.text_edit_singleline(&mut self.mobile);
                ui.label("Apna Naam:");
                ui.text_edit_singleline(&mut self.my_name);
                ui.add_space(12.0);
                if !self.otp_sent {
                    if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("OTP Bhejo")).clicked() {
                        if self.mobile.len() >= 10 { self.otp_sent = true; self.call_msg = "OTP Bhej Diya! Test OTP: 1234".to_string(); }
                        else { self.call_msg = "Pehle 10 Digit Mobile Daalo!".to_string(); }
                    }
                } else {
                    ui.label("OTP Daalo (Test OTP: 1234):");
                    ui.text_edit_singleline(&mut self.otp);
                    if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Login Karo")).clicked() {
                        if self.otp == self.otp_code { self.login_done(); self.call_msg.clear(); }
                        else { self.call_msg = "Galat OTP! 1234 Daalo".to_string(); }
                    }
                }
                if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong()); }
                ui.add_space(10.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Skip - Bina Login Ke Jao")).clicked() { self.login_done(); }
            });
            return;
        }

        // ============ SETTINGS - PURA ============
        if self.screen == Screen::Settings {
            egui::TopBottomPanel::top("set_top").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("< Back").clicked() { self.screen = Screen::Main; }
                    ui.label(egui::RichText::new("  Settings").size(20.0).strong());
                });
            });
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(10.0);
                ui.label(egui::RichText::new("PROFILE EDIT").size(16.0).strong());
                ui.label("Naam Badlo:");
                ui.text_edit_singleline(&mut self.my_name);
                ui.label("Mobile Badlo:");
                ui.text_edit_singleline(&mut self.mobile);
                ui.separator();
                ui.label(egui::RichText::new("STATUS EDIT").size(16.0).strong());
                ui.label(format!("Abhi ka Status: {}", self.status_msg));
                ui.text_edit_singleline(&mut self.new_status);
                if ui.button("Status Update Karo").clicked() && !self.new_status.is_empty() { self.status_msg = self.new_status.clone(); self.new_status.clear(); self.call_msg = "Status Update Ho Gaya!".to_string(); }
                ui.separator();
                ui.label(egui::RichText::new("SECURITY & APP").size(16.0).strong());
                ui.checkbox(&mut self.guard_on, "AT Guard ON / OFF - App Secure");
                ui.checkbox(&mut self.notifications, "Notifications ON / OFF");
                ui.checkbox(&mut self.dark_mode, "Dark Mode ON / OFF");
                if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong()); }
                ui.separator();
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Poster Banwao - Ads me Jao")).clicked() { self.screen = Screen::Main; self.tab = Tab::Ads; }
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Help - AT BRAIN Se Baat Karo")).clicked() { self.screen = Screen::Main; self.selected_chat = "AT BRAIN".to_string(); self.tab = Tab::Chats; }
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Chat History Saaf Karo")).clicked() { self.messages.clear(); self.call_msg = "Chat Saaf Ho Gaya".to_string(); }
                ui.separator();
                ui.label("About: AT World Matter v1.0 - Made for Malik | Kanpur, UP");
                ui.label("Features: Chat, Group, Status, Poster, Calls, Guard");
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Logout")).clicked() { self.screen = Screen::Login; self.otp_sent = false; self.otp.clear(); self.selected_chat.clear(); }
            });
            return;
        }

        // ============ TOP HEADER ============
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("<-").clicked() { if !self.selected_chat.is_empty() { self.selected_chat.clear(); } else { self.tab = Tab::Chats; } }
                ui.label(egui::RichText::new(" AT World Matter").size(19.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("...").clicked() { self.show_menu = !self.show_menu; }
                    if ui.button("Search").clicked() { self.show_search = !self.show_search; }
                });
            });
            if self.show_search { ui.text_edit_singleline(&mut self.search); }
            if self.show_menu {
                ui.separator();
                if ui.button("Settings").clicked() { self.screen = Screen::Settings; self.show_menu = false; }
                if ui.button("Profile - Status Dekho").clicked() { self.screen = Screen::Settings; self.show_menu = false; }
                if ui.button("Logout").clicked() { self.screen = Screen::Login; self.show_menu = false; }
            }
        });

        if !self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("input_bar").show(ctx, |ui| {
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
            });
        }

        if self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("bottom_nav").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 10.0) / 4.0;
                    if ui.add_sized([w, 44.0], egui::Button::new("Chats")).clicked() { self.tab = Tab::Chats; }
                    if ui.add_sized([w, 44.0], egui::Button::new("Updates")).clicked() { self.tab = Tab::Updates; }
                    if ui.add_sized([w, 44.0], egui::Button::new("Ads")).clicked() { self.tab = Tab::Ads; }
                    if ui.add_sized([w, 44.0], egui::Button::new("Calls")).clicked() { self.tab = Tab::Calls; }
                });
            });
        }

        // ============ MAIN ============
        egui::CentralPanel::default().show(ctx, |ui| {
            if !self.selected_chat.is_empty() {
                ui.horizontal(|ui| {
                    if ui.button("< Back").clicked() { self.selected_chat.clear(); }
                    ui.label(egui::RichText::new(format!("  {}", self.selected_chat)).size(19.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Video").clicked() { self.call_msg = format!("{} ko Video Call lag rahi hai...", self.selected_chat); }
                        if ui.button("Call").clicked() { self.call_msg = format!("{} ko Call lag rahi hai...", self.selected_chat); ctx.open_url(egui::OpenUrl { url: "tel:+919999999999".to_string(), new_tab: false }); }
                    });
                });
                if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong()); }
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for m in &self.messages { ui.add_space(6.0); ui.label(egui::RichText::new(format!("{}: {}", m.name, m.text)).size(16.0)); }
                });
                return;
            }
            match self.tab {
                Tab::Chats => {
                    ui.label(egui::RichText::new("Chats").size(18.0).strong());
                    ui.separator();
                    let chats = vec![
                        ("AT BRAIN","Haan Malik! Ka haal ba?"),
                        ("Poster Wala","Poster Ready Hai"),
                        ("Guard Check","Sab Secure Hai"),
                        ("Festival Wala","Happy Festival!"),
                        ("AT Family - GROUP","Group me 5 log hai"),
                    ];
                    for (name, last) in chats {
                        if !self.search.is_empty() && !name.to_lowercase().contains(&self.search.to_lowercase()) { continue; }
                        if ui.add_sized([ui.available_width(), 44.0], egui::Button::new(format!("{} - {}", name, last))).clicked() { self.selected_chat = name.to_string(); self.call_msg.clear(); }
                    }
                },
                Tab::Updates => {
                    ui.label(egui::RichText::new("Updates / Status").size(18.0).strong());
                    ui.separator();
                    ui.label(format!("Mera Status: {}", self.status_msg));
                    ui.separator();
                    ui.label("AT BRAIN ka Status: Naya Poster Aa Gaya!");
                    if ui.add_sized([ui.available_width(), 38.0], egui::Button::new("AT BRAIN ka Status Dekho")).clicked() { self.selected_chat = "AT BRAIN".to_string(); }
                    ui.label("Poster Wala ka Status: Festival Offer 50% OFF");
                    if ui.add_sized([ui.available_width(), 38.0], egui::Button::new("Poster Wala ka Status Dekho")).clicked() { self.selected_chat = "Poster Wala".to_string(); }
                    ui.label("Festival Wala ka Status: Happy Festival!");
                    if ui.add_sized([ui.available_width(), 38.0], egui::Button::new("Festival Wala ka Status Dekho")).clicked() { self.selected_chat = "Festival Wala".to_string(); }
                },
                Tab::Ads => {
                    ui.label(egui::RichText::new("Poster / Ads - 3 Poster").size(20.0).strong());
                    ui.separator();
                    ui.label(egui::RichText::new("1. Festival Poster - 50% OFF - Rs.99").size(16.0).strong());
                    if ui.button("Festival Poster Order Karo - Rs.99").clicked() { self.poster_ordered = "Festival".to_string(); self.call_msg = "Festival Poster Order Ho Gaya.".to_string(); }
                    ui.separator();
                    ui.label(egui::RichText::new("2. Birthday Poster - Rs.149").size(16.0).strong());
                    if ui.button("Birthday Poster Order Karo - Rs.149").clicked() { self.poster_ordered = "Birthday".to_string(); self.call_msg = "Birthday Poster Order Ho Gaya.".to_string(); }
                    ui.separator();
                    ui.label(egui::RichText::new("3. Business Poster - Rs.199").size(16.0).strong());
                    if ui.button("Business Poster Order Karo - Rs.199").clicked() { self.poster_ordered = "Business".to_string(); self.call_msg = "Business Poster Order Ho Gaya.".to_string(); }
                    ui.separator();
                    if !self.poster_ordered.is_empty() {
                        ui.label(format!("Order Kiya: {} Poster", self.poster_ordered));
                        if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Poster Download Karo")).clicked() { ctx.open_url(egui::OpenUrl { url: "https://atworldmatter.com/poster".to_string(), new_tab: false }); }
                    }
                    if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong()); }
                },
                Tab::Calls => {
                    ui.label(egui::RichText::new("Calls").size(18.0).strong());
                    ui.separator();
                    ui.label("Number daal ke Call Karo:");
                    ui.text_edit_singleline(&mut self.call_number);
                    if ui.button("Is Number pe Call Karo").clicked() && !self.call_number.is_empty() { self.call_msg = format!("{} ko Call lag rahi hai...", self.call_number); ctx.open_url(egui::OpenUrl { url: format!("tel:{}", self.call_number), new_tab: false }); }
                    if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong()); }
                    ui.separator();
                    ui.label(egui::RichText::new("Call History").size(16.0).strong());
                    let calls = vec![("AT BRAIN","Aaj, Missed Call"),("Poster Wala","Kal, Outgoing - 2 min"),("Festival Wala","Kal, Incoming - 5 min"),("Guard Check","Parso, Missed Call")];
                    for (name, info) in calls {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} - {}", name, info));
                            if ui.button("Call").clicked() { self.call_msg = format!("{} ko Call lag rahi hai...", name); ctx.open_url(egui::OpenUrl { url: "tel:+919999999999".to_string(), new_tab: false }); }
                            if ui.button("Chat").clicked() { self.selected_chat = name.to_string(); }
                        });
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
    let _ = eframe::run_native("AT World Matter", options, Box::new(|cc| {
        Ok(Box::new(cc.storage.and_then(|s| eframe::get_value(s, eframe::APP_KEY)).unwrap_or_default()) as Box<dyn eframe::App>
    }));
}
#[cfg(not(target_os = "android"))]
fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native("AT World Matter", options, Box::new(|cc| {
        Ok(Box::new(cc.storage.and_then(|s| eframe::get_value(s, eframe::APP_KEY)).unwrap_or_default()) as Box<dyn eframe::App>
    }));
}
