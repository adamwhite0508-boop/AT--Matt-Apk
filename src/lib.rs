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
impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());
        if self.screen == Screen::Login { self.show_login(ctx); return; }
        if self.screen == Screen::Settings { self.show_settings(ctx); return; }
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("<-").clicked() { self.selected_chat.clear(); }
                ui.label(egui::RichText::new("AT World Matter").size(19.0).strong());
                if ui.button("...").clicked() { self.show_menu = !self.show_menu; }
                if ui.button("Search").clicked() { self.show_search = !self.show_search; }
            });
            if self.show_search { ui.text_edit_singleline(&mut self.search); }
            if self.show_menu {
                if ui.button("Settings").clicked() { self.screen = Screen::Settings; self.show_menu = false; }
                if ui.button("Contacts").clicked() { self.tab = Tab::Contacts; self.show_menu = false; }
                if ui.button("Logout").clicked() { self.screen = Screen::Login; self.show_menu = false; }
            }
        });
        if !self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("input_bar").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.input);
                    if ui.button("Bhejo").clicked() && !self.input.trim().is_empty() {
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
                    if ui.button("Chats").clicked() { self.tab = Tab::Chats; }
                    if ui.button("Updates").clicked() { self.tab = Tab::Updates; }
                    if ui.button("Ads").clicked() { self.tab = Tab::Ads; }
                    if ui.button("Calls").clicked() { self.tab = Tab::Calls; }
                    if ui.button("Contacts").clicked() { self.tab = Tab::Contacts; }
                });
            });
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            if !self.selected_chat.is_empty() {
                if ui.button("< Back").clicked() { self.selected_chat.clear(); }
                ui.label(egui::RichText::new(self.selected_chat.clone()).size(19.0).strong());
                if ui.button("Call").clicked() { self.call_msg = format!("{} ko Call lag rahi hai...", self.selected_chat); }
                if ui.button("Video").clicked() { self.call_msg = format!("{} ko Video Call lag rahi hai...", self.selected_chat); }
                if !self.call_msg.is_empty() { ui.label(&self.call_msg); }
                ui.separator();
                for m in &self.messages { ui.label(format!("{}: {}", m.name, m.text)); }
                return;
            }
            if self.tab == Tab::Chats {
                ui.label("Chats");
                ui.separator();
                for name in ["AT BRAIN", "Poster Wala", "Guard Check", "Festival Wala", "AT Family - GROUP"] {
                    if ui.button(name).clicked() { self.selected_chat = name.to_string(); self.call_msg.clear(); }
                }
            }
            if self.tab == Tab::Updates {
                ui.label("Updates / Status");
                ui.separator();
                ui.label(format!("Mera Status: {}", self.status_msg));
                ui.label("AT BRAIN ka Status: Naya Poster Aa Gaya!");
                if ui.button("AT BRAIN ka Status Dekho").clicked() { self.selected_chat = "AT BRAIN".to_string(); }
                ui.label("Poster Wala ka Status: Festival Offer 50% OFF");
                if ui.button("Poster Wala ka Status Dekho").clicked() { self.selected_chat = "Poster Wala".to_string(); }
            }
            if self.tab == Tab::Ads {
                ui.label("Poster / Ads - 3 Poster");
                ui.separator();
                ui.label("1. Festival Poster - Rs.99");
                if ui.button("Festival Order Karo - Rs.99").clicked() { self.poster_ordered = "Festival".to_string(); self.call_msg = "Festival Poster Order Ho Gaya.".to_string(); }
                ui.label("2. Birthday Poster - Rs.149");
                if ui.button("Birthday Order Karo - Rs.149").clicked() { self.poster_ordered = "Birthday".to_string(); self.call_msg = "Birthday Poster Order Ho Gaya.".to_string(); }
                ui.label("3. Business Poster - Rs.199");
                if ui.button("Business Order Karo - Rs.199").clicked() { self.poster_ordered = "Business".to_string(); self.call_msg = "Business Poster Order Ho Gaya.".to_string(); }
                if !self.poster_ordered.is_empty() { ui.label(format!("Order Kiya: {} Poster", self.poster_ordered)); }
                if !self.call_msg.is_empty() { ui.label(&self.call_msg); }
            }
            if self.tab == Tab::Calls {
                ui.label("Calls");
                ui.separator();
                ui.label("Number daal ke Call Karo:");
                ui.text_edit_singleline(&mut self.call_number);
                if ui.button("Is Number pe Call Karo").clicked() && !self.call_number.is_empty() { self.call_msg = format!("{} ko Call lag rahi hai...", self.call_number); }
                if !self.call_msg.is_empty() { ui.label(&self.call_msg); }
                for c in ["AT BRAIN - Aaj, Missed", "Poster Wala - Kal, Outgoing", "Festival Wala - Kal, Incoming"] { ui.label(c); }
            }
            if self.tab == Tab::Contacts {
                ui.label(egui::RichText::new("Contacts - Working Wala").size(18.0).strong());
                ui.separator();
                ui.label("Contact Search Karo:");
                ui.text_edit_singleline(&mut self.contact_search);
                ui.separator();
                ui.label("Naya Contact Add Karo:");
                ui.label("Naam:");
                ui.text_edit_singleline(&mut self.new_contact_name);
                ui.label("Number:");
                ui.text_edit_singleline(&mut self.new_contact_number);
                if ui.button("Contact Add Karo").clicked() {
                    if !self.new_contact_name.is_empty() && !self.new_contact_number.is_empty() {
                        self.contacts.push(Contact { name: self.new_contact_name.clone(), number: self.new_contact_number.clone() });
                        self.call_msg = format!("{} Add Ho Gaya!", self.new_contact_name);
                        self.new_contact_name.clear(); self.new_contact_number.clear();
                    } else { self.call_msg = "Naam + Number Dono Daalo!".to_string(); }
                }
                if !self.call_msg.is_empty() { ui.label(&self.call_msg); }
                ui.separator();
                ui.label(format!("Total Contacts: {}", self.contacts.len()));
                let list = self.contacts.clone();
                let mut open_chat = String::new();
                let mut call_num = String::new();
                let mut call_name = String::new();
                let mut del_idx: Option<usize> = None;
                for (i, c) in list.iter().enumerate() {
                    if !self.contact_search.is_empty() && !c.name.to_lowercase().contains(&self.contact_search.to_lowercase()) { continue; }
                    ui.horizontal(|ui| {
                        ui.label(format!("{} - {}", c.name, c.number));
                        if ui.button("Chat").clicked() { open_chat = c.name.clone(); }
                        if ui.button("Call").clicked() { call_num = c.number.clone(); call_name = c.name.clone(); }
                        if ui.button("Delete").clicked() { del_idx = Some(i); }
                    });
                }
                if !open_chat.is_empty() { self.selected_chat = open_chat; self.call_msg.clear(); }
                if !call_num.is_empty() { self.call_msg = format!("{} ({}) ko Call lag rahi hai...", call_name, call_num); }
                if let Some(i) = del_idx { if i < self.contacts.len() { let n = self.contacts[i].name.clone(); self.contacts.remove(i); self.call_msg = format!("{} Delete Ho Gaya!", n); } }
            }
        });
    }
}
#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_cc| Ok(Box::new(MyApp::default()) as Box<dyn eframe::App>)));
}
#[cfg(not(target_os = "android"))]
fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_cc| Ok(Box::new(MyApp::default()) as Box<dyn eframe::App>)));
}
