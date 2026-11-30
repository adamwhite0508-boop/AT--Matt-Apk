use eframe::egui;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
enum Tab { Chats, Updates, Ads, Calls }
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
enum Screen { Login, Main, Settings }

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Msg { name: String, text: String }

#[derive(serde::Serialize, serde::Deserialize)]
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
    call_msg: String,
    status_msg: String,
    otp: String,
    otp_sent: bool,
    otp_code: String,
    poster_ordered: bool,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            mobile: String::new(), my_name: String::new(), input: String::new(),
            search: String::new(), show_search: false, show_menu: false,
            messages: vec![Msg{name:"AT BRAIN".to_string(), text:"Namaste! AT World Matter me Swagat Hai.".to_string()}],
            screen: Screen::Login, selected_chat: String::new(), tab: Tab::Chats,
            guard_on: true, dark_mode: false, notifications: true,
            call_msg: String::new(), status_msg: String::new(),
            otp: String::new(), otp_sent: false, otp_code: "1234".to_string(),
            poster_ordered: false,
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
        if t.contains("poster") { "Poster Ready Hai Malik! Ads me Order Karo, Download Ho Jayega.".to_string() }
        else if t.contains("hello") || t.contains("hi") { "Haan Malik! Ka haal ba?".to_string() }
        else if t.contains("guard") { "Guard ON Hai. Sab Secure Hai.".to_string() }
        else if t.contains("call") { "Call ke liye Calls wale me jao, waha Call dabao.".to_string() }
        else { "Samajh gaya Malik. Mai AT BRAIN hu.".to_string() }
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

        if self.screen == Screen::Login {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    egui::Frame::new().fill(egui::Color32::from_rgb(255, 193, 7)).corner_radius(16.0).show(ui, |ui| {
                        ui.label(egui::RichText::new(" AT ").size(48.0).strong().color(egui::Color32::BLACK));
                    });
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("AT World Matter").size(24.0).strong().color(egui::Color32::WHITE));
                    ui.label(egui::RichText::new("Poster | Festival | Guard | Chat").color(egui::Color32::WHITE));
                });
                ui.add_space(25.0);
                ui.label("Mobile Number:");
                ui.text_edit_singleline(&mut self.mobile);
                ui.add_space(8.0);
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
                    ui.add_space(8.0);
                    if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("OTP Verify Karke Login Karo")).clicked() {
                        if self.otp == self.otp_code { self.login_done(); self.call_msg.clear(); }
                        else { self.call_msg = "Galat OTP! 1234 Daalo".to_string(); }
                    }
                }
                if !self.call_msg.is_empty() {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong());
                }
                ui.add_space(10.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Skip - Bina Login Ke Jao")).clicked() { self.login_done(); }
            });
            return;
        }

        if self.screen == Screen::Settings {
            egui::TopBottomPanel::top("set_top").show(ctx, |ui| {
                ui.add_space(6.0);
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
                if ui.checkbox(&mut self.guard_on, "AT Guard ON / OFF").changed() {
                    if self.guard_on { self.call_msg = "Guard ON Ho Gaya".to_string(); } else { self.call_msg = "Guard OFF Ho Gaya".to_string(); }
                }
                if ui.checkbox(&mut self.notifications, "Notifications ON").changed() { self.call_msg = "Notifications Badal Gaya".to_string(); }
                if ui.checkbox(&mut self.dark_mode, "Dark Mode").changed() { self.call_msg = "Dark Mode Badal Gaya".to_string(); }
                // YAHI LINE FIX KI HAI - EXTRA ) HATAYA
                if !self.call_msg.is_empty() {
                    ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong());
                }
                ui.separator();
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Poster Banwao - Order Karo")).clicked() { self.screen = Screen::Main; self.tab = Tab::Ads; }
                ui.add_space(6.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Festival Offer - 50% OFF")).clicked() { self.screen = Screen::Main; self.tab = Tab::Ads; }
                ui.add_space(6.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Help - AT BRAIN Se Baat Karo")).clicked() { self.screen = Screen::Main; self.selected_chat = "AT BRAIN".to_string(); self.tab = Tab::Chats; }
                ui.add_space(6.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Chat History Saaf Karo")).clicked() { self.messages.clear(); self.call_msg = "Chat Saaf Ho Gaya".to_string(); }
                ui.separator();
