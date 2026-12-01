use eframe::egui;
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
enum Tab { Chats, Updates, Ads, Calls, Contacts }
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
enum Screen { Login, Main, Settings }
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Msg { name: String, text: String }
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Contact { name: String, number: String }
#[derive(serde::Serialize, serde::Deserialize)]
struct MyApp {
    mobile: String, my_name: String, input: String, search: String,
    show_search: bool, show_menu: bool, messages: Vec<Msg>,
    screen: Screen, selected_chat: String, tab: Tab,
    guard_on: bool, dark_mode: bool, notifications: bool,
    call_msg: String, status_msg: String, otp: String,
    otp_sent: bool, otp_code: String, poster_ordered: String,
    call_number: String, new_status: String,
    contacts: Vec<Contact>, new_contact_name: String, new_contact_number: String, contact_search: String,
}
impl Default for MyApp {
    fn default() -> Self {
        Self {
            mobile: String::new(), my_name: String::new(), input: String::new(),
            search: String::new(), show_search: false, show_menu: false,
            messages: vec![
                Msg{name:"AT BRAIN".to_string(), text:"Namaste Malik! AT World Matter me Swagat Hai.".to_string()},
                Msg{name:"Poster Wala".to_string(), text:"Poster Ready Hai, Ads me dekho.".to_string()},
            ],
            contacts: vec![
                Contact{name:"AT BRAIN".to_string(), number:"9999999999".to_string()},
                Contact{name:"Poster Wala".to_string(), number:"8888888888".to_string()},
                Contact{name:"Guard Check".to_string(), number:"7777777777".to_string()},
                Contact{name:"Festival Wala".to_string(), number:"6666666666".to_string()},
                Contact{name:"AT Family - GROUP".to_string(), number:"5555555555".to_string()},
            ],
            screen: Screen::Login, selected_chat: String::new(), tab: Tab::Chats,
            guard_on: true, dark_mode: false, notifications: true,
            call_msg: String::new(), status_msg: "AT World Matter - Malik is here!".to_string(),
            otp: String::new(), otp_sent: false, otp_code: "1234".to_string(),
            poster_ordered: String::new(), call_number: String::new(), new_status: String::new(),
            new_contact_name: String::new(), new_contact_number: String::new(), contact_search: String::new(),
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
    fn bot_reply(&self, text: &str) -> String {
        let t = text.to_lowercase();
        if t.contains("poster") { "Poster Ready Hai Malik! Ads me 3 Poster Hai.".to_string() }
        else if t.contains("guard") { "Guard ON Hai Malik. Sab Secure Hai.".to_string() }
        else if t.contains("festival") { "Festival Poster 50% OFF me hai! Ads me Order Karo.".to_string() }
        else { "Samajh gaya Malik. Mai AT BRAIN hu.".to_string() }
    }
    fn show_login(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(40.0);
            ui.label(egui::RichText::new("AT World Matter").size(24.0).strong());
            ui.label("Poster | Festival | Guard | Chat | Status | Group | Contact");
            ui.add_space(20.0);
            ui.label("Mobile Number:");
            ui.text_edit_singleline(&mut self.mobile);
            ui.label("Apna Naam:");
            ui.text_edit_singleline(&mut self.my_name);
            if !self.otp_sent {
                if ui.button("OTP Bhejo").clicked() {
                    if self.mobile.len() >= 10 { self.otp_sent = true; self.call_msg = "OTP: 1234".to_string(); }
                    else { self.call_msg = "10 Digit Mobile Daalo!".to_string(); }
                }
            } else {
                ui.label("OTP Daalo (1234):");
                ui.text_edit_singleline(&mut self.otp);
                if ui.button("Login Karo").clicked() {
                    if self.otp == self.otp_code { self.login_done(); self.call_msg.clear(); }
                    else { self.call_msg = "Galat OTP! 1234 Daalo".to_string(); }
                }
            }
            if !self.call_msg.is_empty() { ui.label(&self.call_msg); }
            if ui.button("Skip - Bina Login Ke Jao").clicked() { self.login_done(); }
        });
    }
    fn show_settings(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            if ui.button("< Back").clicked() { self.screen = Screen::Main; }
            ui.label(egui::RichText::new("Settings").size(20.0).strong());
            ui.label("Naam Badlo:");
            ui.text_edit_singleline(&mut self.my_name);
            ui.label("Mobile Badlo:");
            ui.text_edit_singleline(&mut self.mobile);
            ui.label(format!("Status: {}", self.status_msg));
            ui.text_edit_singleline(&mut self.new_status);
            if ui.button("Status Update Karo").clicked() && !self.new_status.is_empty() { self.status_msg = self.new_status.clone(); self.new_status.clear(); self.call_msg = "Status Update Ho Gaya!".to_string(); }
            ui.checkbox(&mut self.guard_on, "AT Guard ON / OFF");
            ui.checkbox(&mut self.notifications, "Notifications ON / OFF");
            ui.checkbox(&mut self.dark_mode, "Dark Mode ON / OFF");
            if !self.call_msg.is_empty() { ui.label(&self.call_msg); }
            if ui.button("Poster Banwao - Ads me Jao").clicked() { self.screen = Screen::Main; self.tab = Tab::Ads; }
            if ui.button("Contacts Dekho").clicked() { self.screen = Screen::Main; self.tab = Tab::Contacts; }
            if ui.button("Help - AT BRAIN Se Baat Karo").clicked() { self.screen = Screen::Main; self.selected_chat = "AT BRAIN".to_string(); }
            if ui.button("Chat History Saaf Karo").clicked() { self.messages.clear(); self.call_msg = "Chat Saaf Ho Gaya".to_string(); }
            ui.label("About: AT World Matter v1.0 - Made for Malik | Kanpur, UP");
            if ui.button("Logout").clicked() { self.screen = Screen::Login; self.otp_sent = false; self.otp.clear(); self.selected_chat.clear(); }
        });
    }
}
