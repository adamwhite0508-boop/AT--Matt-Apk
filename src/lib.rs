use eframe::egui;

#[derive(Clone, PartialEq)]
enum Tab { Chats, Updates, Ads, Calls }
#[derive(Clone, PartialEq)]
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
        else if t.contains("call") { "Call ke liye Calls wale me jao, waha 📞 dabao.".to_string() }
        else { "Samajh gaya Malik. Mai AT BRAIN hu.".to_string() }
    }
}

impl eframe::App for MyApp {
    // ===== CHAT SAVE - APP BAND KARKE KHOLOGE TO CHAT RAHEGA =====
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if !self.selected_chat.is_empty() { self.selected_chat.clear(); }
            else if self.screen == Screen::Settings { self.screen = Screen::Main; }
            else if self.tab != Tab::Chats { self.tab = Tab::Chats; }
        }

        // ===== OCEAN BLUE =====
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(0, 119, 182);
        visuals.window_fill = egui::Color32::from_rgb(0, 119, 182);
        visuals.override_text_color = Some(egui::Color32::WHITE);
        ctx.set_visuals(visuals);

        // ===== LOGIN + OTP =====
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
                    if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("OTP Bhejo 📩")).clicked() {
                        if self.mobile.len() >= 10 { self.otp_sent = true; self.call_msg = "OTP Bhej Diya! Test OTP: 1234".to_string(); }
                        else { self.call_msg = "Pehle 10 Digit Mobile Daalo!".to_string(); }
                    }
                } else {
                    ui.label("OTP Daalo (Test OTP: 1234):");
                    ui.text_edit_singleline(&mut self.otp);
                    ui.add_space(8.0);
                    if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("OTP Verify Karke Login Karo ✅")).clicked() {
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

        // ===== SETTINGS =====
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
                if ui.checkbox(&mut self.guard_on, "AT Guard ON / OFF").changed() { self.call_msg = if self.guard_on {"Guard ON ✅".to_string()} else {"Guard OFF ❌".to_string()}; }
                if ui.checkbox(&mut self.notifications, "Notifications ON").changed() { self.call_msg = "Notifications Badal Gaya".to_string(); }
                if ui.checkbox(&mut self.dark_mode, "Dark Mode").changed() { self.call_msg = "Dark Mode Badal Gaya".to_string(); }
                if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7))).strong()); }
                ui.separator();
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Poster Banwao - Order Karo")).clicked() { self.screen = Screen::Main; self.tab = Tab::Ads; }
                ui.add_space(6.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Festival Offer - 50% OFF")).clicked() { self.screen = Screen::Main; self.tab = Tab::Ads; }
                ui.add_space(6.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Help - AT BRAIN Se Baat Karo")).clicked() { self.screen = Screen::Main; self.selected_chat = "AT BRAIN".to_string(); self.tab = Tab::Chats; }
                ui.add_space(6.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Chat History Saaf Karo 🗑️")).clicked() { self.messages.clear(); self.call_msg = "Chat Saaf Ho Gaya ✅".to_string(); }
                ui.separator();
                ui.label("About: AT World Matter v1.0 - Made for Malik | Lucknow, UP");
                ui.add_space(15.0);
                if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Logout")).clicked() { self.screen = Screen::Login; self.otp_sent = false; self.otp.clear(); self.selected_chat.clear(); }
            });
            return;
        }

        // ===== HEADER - GAP FIX =====
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("←").clicked() { if !self.selected_chat.is_empty() { self.selected_chat.clear(); } else { self.tab = Tab::Chats; } }
                ui.add_space(4.0);
                egui::Frame::new().fill(egui::Color32::from_rgb(255, 193, 7)).corner_radius(8.0).show(ui, |ui| {
                    ui.label(egui::RichText::new(" AT ").size(24.0).strong().color(egui::Color32::BLACK));
                });
                ui.add_space(8.0);
                ui.label(egui::RichText::new("AT World Matter").size(19.0).strong());
                ui.add_space(8.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("...").clicked() { self.show_menu = !self.show_menu; }
                    ui.add_space(6.0);
                    if ui.button("Search").clicked() { self.show_search = !self.show_search; }
                });
            });
            if self.show_search { ui.add_space(5.0); ui.text_edit_singleline(&mut self.search); }
            if self.show_menu {
                ui.separator();
                if ui.button("Settings").clicked() { self.screen = Screen::Settings; self.show_menu = false; }
                if ui.button("Profile").clicked() { self.screen = Screen::Settings; self.show_menu = false; }
                if ui.button("New Chat").clicked() { self.selected_chat.clear(); self.show_menu = false; }
                if ui.button("Logout").clicked() { self.screen = Screen::Login; self.show_menu = false; }
            }
            ui.add_space(4.0);
        });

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
                ui.add_space(8.0);
            });
        }

        if self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("bottom_nav").show(ctx, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 10.0) / 4.0;
                    if ui.add_sized([w, 44.0], egui::Button::new("Chats")).clicked() { self.tab = Tab::Chats; self.call_msg.clear(); }
                    if ui.add_sized([w, 44.0], egui::Button::new("Updates")).clicked() { self.tab = Tab::Updates; }
                    if ui.add_sized([w, 44.0], egui::Button::new("Ads")).clicked() { self.tab = Tab::Ads; }
                    if ui.add_sized([w, 44.0], egui::Button::new("Calls")).clicked() { self.tab = Tab::Calls; }
                });
                ui.add_space(4.0);
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if !self.selected_chat.is_empty() {
                ui.horizontal(|ui| {
                    if ui.button("< Back").clicked() { self.selected_chat.clear(); }
                    ui.label(egui::RichText::new(format!("  {}", self.selected_chat)).size(19.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // ===== ASLI CALL - DIALER KHULEGA =====
                        if ui.button("📞 Call").clicked() {
                            self.call_msg = format!("{} ko Call lag rahi hai... 📞 Dialer khul raha hai", self.selected_chat);
                            ctx.open_url(egui::OpenUrl { url: "tel:+919999999999".to_string(), new_tab: false });
                        }
                    });
                });
                if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong()); }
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
                    egui::Frame::new().fill(egui::Color32::from_rgb(255, 193, 7)).corner_radius(14.0).show(ui, |ui| {
                        ui.add_space(10.0);
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("🎉 FESTIVAL DHAMAKA 🎉").size(19.0).strong().color(egui::Color32::BLACK));
                            ui.label(egui::RichText::new("50% OFF - Best Poster").size(15.0).strong().color(egui::Color32::BLACK));
                            ui.label(egui::RichText::new("AT World Matter").size(13.0).color(egui::Color32::BLACK));
                            ui.label(egui::RichText::new("Order Karo Abhi!").size(13.0).color(egui::Color32::BLACK));
                        });
                        ui.add_space(8.0);
                        ui.vertical_centered(|ui| {
                            if ui.add_sized([180.0, 36.0], egui::Button::new("Poster Banwao 👆")).clicked() { self.tab = Tab::Ads; }
                        });
                        ui.add_space(10.0);
                    });
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Chats").size(18.0).strong());
                    ui.separator();
                    let chats = vec![("AT BRAIN","Haan Malik! Ka haal ba?"),("Poster Wala","Poster Ready Hai"),("Guard Check","Sab Secure Hai"),("Festival Wala","Happy Festival!")];
                    for (name, last) in chats {
                        if !self.search.is_empty() && !name.to_lowercase().contains(&self.search.to_lowercase()) { continue; }
                        if ui.add_sized([ui.available_width(), 44.0], egui::Button::new(format!("{} - {}", name, last))).clicked() { self.selected_chat = name.to_string(); self.call_msg.clear(); }
                        ui.separator();
                    }
                },
                Tab::Updates => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Updates").size(18.0).strong());
                    ui.separator();
                    if !self.status_msg.is_empty() { ui.label(egui::RichText::new(&self.status_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong()); ui.add_space(6.0); }
                    ui.label("AT BRAIN ka Status: Naya Poster Aa Gaya!");
                    if ui.add_sized([ui.available_width(), 38.0], egui::Button::new("AT BRAIN ka Status Dekho 👀")).clicked() { self.status_msg = "Status Dekh Liya ✅".to_string(); self.selected_chat = "AT BRAIN".to_string(); }
                    ui.add_space(10.0);
                    ui.label("Festival Wala Status: Happy Festival!");
                    if ui.add_sized([ui.available_width(), 38.0], egui::Button::new("Festival Wala Status Dekho 👀")).clicked() { self.status_msg = "Festival Status Dekh Liya ✅".to_string(); self.selected_chat = "Festival Wala".to_string(); }
                },
                Tab::Ads => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Poster / Ads").size(20.0).strong().color(egui::Color32::WHITE));
                    ui.separator();
                    // ===== ASLI POSTER CARD =====
                    egui::Frame::new().fill(egui::Color32::WHITE).corner_radius(12.0).show(ui, |ui| {
                        ui.add_space(10.0);
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new("🎉 AT POSTER 🎉").size(24.0).strong().color(egui::Color32::BLACK));
                            ui.label(egui::RichText::new("Festival Offer - 50% OFF").size(16.0).color(egui::Color32::BLACK));
                            ui.label(egui::RichText::new("AT World Matter - Best Poster").size(14.0).color(egui::Color32::BLACK));
                            ui.label(egui::RichText::new("Price: ₹99 Only (Pehle ₹199)").size(16.0).strong().color(egui::Color32::from_rgb(0, 119, 182)));
                        });
                        ui.add_space(10.0);
                    });
                    ui.add_space(10.0);
                    if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Poster Order Karo - ₹99")).clicked() {
                        self.poster_ordered = true;
                        self.call_msg = "Poster Order Ho Gaya ✅ AT BRAIN ko 'poster' likh ke bhejo!".to_string();
                    }
                    if self.poster_ordered {
                        ui.add_space(8.0);
                        if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Poster Download Karo ⬇️")).clicked() {
                            self.call_msg = "Poster Download Ho Raha Hai... ⬇️ Gallery me dekho!".to_string();
                            ctx.open_url(egui::OpenUrl { url: "https://atworldmatter.com/poster".to_string(), new_tab: false });
                        }
                    }
                    if !self.call_msg.is_empty() { ui.add_space(8.0); ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong()); }
                    ui.add_space(8.0);
                    if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("AT BRAIN Se Baat Karo")).clicked() { self.selected_chat = "AT BRAIN".to_string(); self.tab = Tab::Chats; }
                },
                Tab::Calls => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Calls").size(18.0).strong());
                    ui.separator();
                    if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(egui::Color32::from_rgb(255, 193, 7)).strong().size(15.0)); ui.add_space(8.0); }
                    let calls = vec![("AT BRAIN","Aaj, Missed Call"),("Poster Wala","Kal, Outgoing Call"),("Festival Wala","Kal, Incoming Call"),("Guard Check","Parso, Missed Call")];
                    for (name, info) in calls {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} - {}", name, info));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("📞 Call").clicked() {
                                    self.call_msg = format!("{} ko Call lag rahi hai... 📞", name);
                                    ctx.open_url(egui::OpenUrl { url: "tel:+919999999999".to_string(), new_tab: false });
                                }
                                if ui.button("Chat").clicked() { self.selected_chat = name.to_string(); self.call_msg.clear(); }
                            });
                        });
                        ui.separator();
                    }
                    ui.add_space(10.0);
                    if ui.add_sized([ui.available_width(), 44.0], egui::Button::new("Call History Saaf Karo")).clicked() { self.call_msg = "Call History Saaf Ho Gayi ✅".to_string(); }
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
