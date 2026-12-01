use eframe::egui;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
enum Tab { Chats, Updates, Ads, Calls, Contacts }
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
enum Screen { Login, Main, Settings }
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Msg { name: String, text: String }
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Contact { name: String, number: String }

fn theme_list() -> Vec<(String, egui::Color32)> {
    vec![
        ("Neela".to_string(), egui::Color32::from_rgb(0,153,255)),
        ("Hara".to_string(), egui::Color32::from_rgb(7,94,84)),
        ("Kaala".to_string(), egui::Color32::from_rgb(17,17,17)),
        ("Baingani".to_string(), egui::Color32::from_rgb(124,77,255)),
        ("Narangi".to_string(), egui::Color32::from_rgb(255,109,0)),
        ("Gulabi".to_string(), egui::Color32::from_rgb(233,30,99)),
    ]
}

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
    #[serde(default)] theme_idx: usize,
    #[serde(default)] show_colour: bool,
    #[serde(default)] custom_r: u8,
    #[serde(default)] custom_g: u8,
    #[serde(default)] custom_b: u8,
    #[serde(default)] use_custom: bool,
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
            theme_idx: 0, show_colour: false,
            custom_r: 0, custom_g: 153, custom_b: 255, use_custom: false,
        }
    }
}
impl Default for Screen { fn default() -> Self { Screen::Login } }
impl Default for Tab { fn default() -> Self { Tab::Chats } }

impl MyApp {
    fn main_color(&self) -> egui::Color32 {
        if self.use_custom {
            egui::Color32::from_rgb(self.custom_r, self.custom_g, self.custom_b)
        } else {
            theme_list()[self.theme_idx].1
        }
    }
    fn login_done(&mut self) {
        if self.my_name.trim().is_empty() { self.my_name = "Malik".to_string(); }
        self.screen = Screen::Main;
    }
    fn bot_reply(&self, text: &str) -> String {
        let t = text.to_lowercase();
        if t.contains("poster") { "Poster Ready Hai Malik! Ads me 3 Poster Hai.".to_string() }
        else if t.contains("guard") { "Guard ON Hai Malik. Sab Secure Hai.".to_string() }
        else if t.contains("festival") { "Festival Poster 50% OFF me hai! Ads me Order Karo.".to_string() }
        else if t.contains("hi") || t.contains("hello") || t.contains("namaste") { "Namaste Malik! Kaise ho? Bolo kya kaam hai?".to_string() }
        else { "Samajh gaya Malik. Mai AT BRAIN hu. Bolo Poster chahiye?".to_string() }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let main = self.main_color();

        // SCREEN AUTO + STYLE FIX
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 8.0);
        ctx.set_style(style);
        ctx.set_visuals(egui::Visuals::light());

        // PHONE WALA BACK BUTTON - Alag Back nahi hai
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if !self.selected_chat.is_empty() { self.selected_chat.clear(); }
            else if self.screen == Screen::Settings { self.screen = Screen::Main; }
            else if self.show_colour { self.show_colour = false; }
            else if self.show_menu { self.show_menu = false; }
        }

        // FULL COLOUR PICKER - Ready + Apna Colour
        if self.show_colour {
            egui::Window::new("Apna Colour Chuno - Jo Mann Kare").collapsible(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.set_width(300.0);
                ui.label("1. Ready Colour - Dabao:");
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (i, (nm, col)) in theme_list().iter().enumerate() {
                        if ui.add_sized([86.0, 38.0], egui::Button::new(egui::RichText::new(nm.clone()).color(*col).strong())).clicked() {
                            self.theme_idx = i;
                            self.use_custom = false;
                            self.call_msg = format!("{} Colour Lag Gaya!", nm);
                            self.show_colour = false;
                        }
                    }
                });
                ui.add_space(12.0);
                ui.separator();
                ui.label(egui::RichText::new("2. Apna Colour Banao - Apni Marzi Se:").strong().size(15.0));
                ui.label("Slider ghumao, colour live dekho:");
                ui.add_space(6.0);
                let preview = egui::Color32::from_rgb(self.custom_r, self.custom_g, self.custom_b);
                ui.horizontal(|ui| {
                    ui.label("Preview:");
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(60.0, 30.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 6.0, preview);
                    ui.label(format!("R:{} G:{} B:{}", self.custom_r, self.custom_g, self.custom_b));
                });
                ui.add_space(6.0);
                ui.label("Red:");
                ui.add(egui::Slider::new(&mut self.custom_r, 0..=255).text("Red"));
                ui.label("Green:");
                ui.add(egui::Slider::new(&mut self.custom_g, 0..=255).text("Green"));
                ui.label("Blue:");
                ui.add(egui::Slider::new(&mut self.custom_b, 0..=255).text("Blue"));
                ui.add_space(10.0);
                if ui.add_sized([f32::INFINITY, 46.0], egui::Button::new(egui::RichText::new("Ye Wala Colour Lagao").color(egui::Color32::WHITE).strong()).fill(preview)).clicked() {
                    self.use_custom = true;
                    self.call_msg = "Tumhara Apna Colour Lag Gaya!".to_string();
                    self.show_colour = false;
                }
                ui.add_space(8.0);
                if ui.button("Band Karo").clicked() { self.show_colour = false; }
            });
        }

        // LOGIN SCREEN
        if self.screen == Screen::Login {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::WHITE).inner_margin(20.0)).show(ctx, |ui| {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("AT").size(50.0).strong().color(main));
                    ui.label(egui::RichText::new("AT World Matter").size(26.0).strong().color(main));
                    ui.label(egui::RichText::new("Poster | Festival | Guard | Chat").color(egui::Color32::GRAY));
                });
                ui.add_space(30.0);
                ui.label("Mobile Number:");
                ui.add(egui::TextEdit::singleline(&mut self.mobile).hint_text("10 Digit Mobile").desired_width(f32::INFINITY));
                ui.add_space(12.0);
                ui.label("Apna Naam:");
                ui.add(egui::TextEdit::singleline(&mut self.my_name).hint_text("Apna Naam").desired_width(f32::INFINITY));
                ui.add_space(18.0);
                if !self.otp_sent {
                    if ui.add_sized([f32::INFINITY, 50.0], egui::Button::new(egui::RichText::new("OTP Bhejo").color(egui::Color32::WHITE).size(17.0).strong()).fill(main)).clicked() {
                        if self.mobile.len() >= 10 { self.otp_sent = true; self.call_msg = "OTP: 1234".to_string(); }
                        else { self.call_msg = "10 Digit Mobile Daalo!".to_string(); }
                    }
                } else {
                    ui.label("OTP Daalo (1234):");
                    ui.add(egui::TextEdit::singleline(&mut self.otp).hint_text("1234").desired_width(f32::INFINITY));
                    ui.add_space(12.0);
                    if ui.add_sized([f32::INFINITY, 50.0], egui::Button::new(egui::RichText::new("Login Karo").color(egui::Color32::WHITE).size(17.0).strong()).fill(main)).clicked() {
                        if self.otp == self.otp_code { self.login_done(); self.call_msg.clear(); }
                        else { self.call_msg = "Galat OTP! 1234 Daalo".to_string(); }
                    }
                }
                ui.add_space(10.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(&self.call_msg).color(main).strong());
                    ui.add_space(8.0);
                    if ui.button("Skip - Bina Login Ke Jao").clicked() { self.login_done(); }
                    ui.add_space(20.0);
                    ui.label("Made for Malik | Kanpur, UP");
                });
            });
            return;
        }

        // SETTINGS SCREEN
        if self.screen == Screen::Settings {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::from_rgb(236,229,221)).inner_margin(14.0)).show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label(egui::RichText::new("Settings").size(24.0).strong().color(main));
                    ui.label("Phone ke Back se wapas jao");
                    ui.add_space(10.0);
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new("App ka Colour").strong().size(16.0));
                        if self.use_custom { ui.label(format!("Abhi: Apna Colour R:{} G:{} B:{}", self.custom_r, self.custom_g, self.custom_b)); }
                        else { ui.label(format!("Abhi: {}", theme_list()[self.theme_idx].0)); }
                        ui.add_space(6.0);
                        if ui.add_sized([f32::INFINITY, 44.0], egui::Button::new(egui::RichText::new("Colour Badlo - Apni Marzi Ka").color(egui::Color32::WHITE).strong()).fill(main)).clicked() { self.show_colour = true; }
                    });
                    ui.add_space(10.0);
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label("Naam:"); ui.text_edit_singleline(&mut self.my_name);
                        ui.label("Mobile:"); ui.text_edit_singleline(&mut self.mobile);
                        ui.label(format!("Status: {}", self.status_msg));
                        ui.text_edit_singleline(&mut self.new_status);
                        if ui.button("Status Update Karo").clicked() && !self.new_status.is_empty() { self.status_msg = self.new_status.clone(); self.new_status.clear(); self.call_msg = "Status Update Ho Gaya!".to_string(); }
                        ui.checkbox(&mut self.guard_on, "AT Guard ON / OFF");
                        ui.checkbox(&mut self.notifications, "Notifications ON / OFF");
                        ui.checkbox(&mut self.dark_mode, "Dark Mode ON / OFF");
                    });
                    ui.add_space(10.0);
                    if ui.add_sized([f32::INFINITY, 42.0], egui::Button::new("Poster Banwao - Ads me Jao")).clicked() { self.screen = Screen::Main; self.tab = Tab::Ads; }
                    if ui.add_sized([f32::INFINITY, 42.0], egui::Button::new("Contacts Dekho")).clicked() { self.screen = Screen::Main; self.tab = Tab::Contacts; }
                    if ui.add_sized([f32::INFINITY, 42.0], egui::Button::new("Chat History Saaf Karo")).clicked() { self.messages.clear(); self.call_msg = "Chat Saaf Ho Gaya".to_string(); }
                    if ui.add_sized([f32::INFINITY, 42.0], egui::Button::new("Logout")).clicked() { self.screen = Screen::Login; self.otp_sent = false; self.otp.clear(); }
                    ui.label(&self.call_msg);
                });
            });
            return;
        }

        // TOP BAR
        egui::TopBottomPanel::top("top_bar").exact_height(58.0).frame(egui::Frame::new().fill(main).inner_margin(egui::Margin::symmetric(14, 12))).show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(egui::RichText::new("AT World Matter").size(20.0).strong().color(egui::Color32::WHITE));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(egui::RichText::new("⋮").color(egui::Color32::WHITE).size(22.0)).frame(false)).clicked() { self.show_menu = !self.show_menu; }
                    if ui.add(egui::Button::new(egui::RichText::new("🎨").color(egui::Color32::WHITE).size(18.0)).frame(false)).clicked() { self.show_colour = true; }
                    if ui.add(egui::Button::new(egui::RichText::new("🔍").color(egui::Color32::WHITE).size(18.0)).frame(false)).clicked() { self.show_search = !self.show_search; }
                });
            });
            if self.show_search {
                ui.add_space(6.0);
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Search karo...").desired_width(f32::INFINITY));
            }
            if self.show_menu {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Settings").clicked() { self.screen = Screen::Settings; self.show_menu = false; }
                    if ui.button("Colour Badlo").clicked() { self.show_colour = true; self.show_menu = false; }
                    if ui.button("Contacts").clicked() { self.tab = Tab::Contacts; self.show_menu = false; self.selected_chat.clear(); }
                    if ui.button("Logout").clicked() { self.screen = Screen::Login; self.show_menu = false; }
                });
            }
        });

        // BOTTOM BAR
        if !self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("chat_input").exact_height(66.0).frame(egui::Frame::new().fill(egui::Color32::WHITE).inner_margin(10.0)).show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.input).hint_text("Message likho...").desired_width(ui.available_width() - 92.0));
                    if ui.add_sized([82.0, 40.0], egui::Button::new(egui::RichText::new("BHEJO").color(egui::Color32::WHITE).strong()).fill(main)).clicked() && !self.input.trim().is_empty() {
                        let txt = self.input.clone();
                        self.messages.push(Msg { name: self.my_name.clone(), text: txt.clone() });
                        self.input.clear();
                        let reply = self.bot_reply(&txt);
                        let cn = self.selected_chat.clone();
                        self.messages.push(Msg { name: cn, text: reply });
                    }
                });
            });
        } else {
            egui::TopBottomPanel::bottom("tab_bar").exact_height(58.0).frame(egui::Frame::new().fill(egui::Color32::WHITE).inner_margin(egui::Margin::symmetric(6, 12))).show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    for (t, label) in [(Tab::Chats,"Chats"),(Tab::Updates,"Updates"),(Tab::Ads,"Ads"),(Tab::Calls,"Calls"),(Tab::Contacts,"Contacts")] {
                        let is_sel = self.tab == t;
                        let txt = if is_sel { egui::RichText::new(label).strong().color(main).size(15.0) } else { egui::RichText::new(label).color(egui::Color32::GRAY).size(15.0) };
                        if ui.button(txt).clicked() { self.tab = t; }
                    }
                });
            });
        }

        // CENTER
        egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::from_rgb(236,229,221)).inner_margin(12.0)).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                if !self.selected_chat.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&self.selected_chat).size(19.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("📹 Video").clicked() { self.call_msg = format!("{} ko Video Call lag rahi hai...", self.selected_chat); }
                            if ui.button("📞 Call").clicked() { self.call_msg = format!("{} ko Call lag rahi hai...", self.selected_chat); }
                        });
                    });
                    ui.label("Phone ke Back se wapas jao");
                    ui.separator();
                    if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(main).strong()); }
                    for m in &self.messages {
                        let is_me = m.name == self.my_name;
                        ui.horizontal(|ui| {
                            if is_me { ui.add_space(50.0); }
                            egui::Frame::new().fill(if is_me { egui::Color32::from_rgb(220,248,198) } else { egui::Color32::WHITE }).corner_radius(12.0).inner_margin(10.0).show(ui, |ui| {
                                ui.set_max_width(280.0);
                                ui.label(egui::RichText::new(&m.name).size(11.0).strong().color(main));
                                ui.label(egui::RichText::new(&m.text).size(15.0));
                            });
                        });
                        ui.add_space(6.0);
                    }
                    return;
                }

                if self.tab == Tab::Chats {
                    ui.label(egui::RichText::new("Chats").size(20.0).strong());
                    ui.add_space(8.0);
                    for name in ["AT BRAIN", "Poster Wala", "Guard Check", "Festival Wala", "AT Family - GROUP"] {
                        ui.group(|ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let first = name.chars().next().unwrap_or('A').to_string();
                                ui.label(egui::RichText::new(format!(" {} ", first)).size(22.0).strong().color(egui::Color32::WHITE).background_color(main));
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(name).size(16.0).strong());
                                    ui.label(egui::RichText::new("Tap karke chat karo...").color(egui::Color32::GRAY).size(12.0));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("Chat >").clicked() { self.selected_chat = name.to_string(); self.call_msg.clear(); }
                                });
                            });
                        });
                        ui.add_space(8.0);
                    }
                }
                if self.tab == Tab::Updates {
                    ui.label(egui::RichText::new("Updates / Status").size(20.0).strong());
                    ui.add_space(8.0);
                    ui.group(|ui| { ui.set_width(ui.available_width()); ui.label(egui::RichText::new("Mera Status").strong()); ui.label(&self.status_msg); });
                    for (n,s) in [("AT BRAIN","Naya Poster Aa Gaya!"),("Poster Wala","Festival Offer 50% OFF"),("Festival Wala","Happy Festival!")] {
                        ui.add_space(8.0);
                        ui.group(|ui| { ui.set_width(ui.available_width()); ui.label(format!("{} - {}", n, s)); if ui.button("Status Dekho").clicked() { self.selected_chat = n.to_string(); } });
                    }
                }
                if self.tab == Tab::Ads {
                    ui.label(egui::RichText::new("Poster / Ads").size(20.0).strong());
                    ui.add_space(8.0);
                    for (title, price) in [("Festival Poster","Rs.99"),("Birthday Poster","Rs.149"),("Business Poster","Rs.199")] {
                        ui.group(|ui| {
                            ui.set_width(ui.available_width());
                            ui.label(egui::RichText::new(title).size(17.0).strong());
                            ui.label(egui::RichText::new(price).size(15.0).color(main).strong());
                            if ui.add_sized([f32::INFINITY, 42.0], egui::Button::new(egui::RichText::new(format!("Order Karo - {}", price)).color(egui::Color32::WHITE).strong()).fill(main)).clicked() { self.poster_ordered = title.to_string(); self.call_msg = format!("{} Order Ho Gaya", title); }
                        });
                        ui.add_space(8.0);
                    }
                    if !self.poster_ordered.is_empty() { ui.label(egui::RichText::new(format!("Order Kiya: {}", self.poster_ordered)).strong().color(main)); }
                    ui.label(&self.call_msg);
                }
                if self.tab == Tab::Calls {
                    ui.label(egui::RichText::new("Calls").size(20.0).strong());
                    ui.add_space(8.0);
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label("Number daal ke Call Karo:");
                        ui.text_edit_singleline(&mut self.call_number);
                        if ui.add_sized([f32::INFINITY, 42.0], egui::Button::new("Is Number pe Call Karo")).clicked() && !self.call_number.is_empty() { self.call_msg = format!("{} ko Call lag rahi hai...", self.call_number); }
                        ui.label(&self.call_msg);
                    });
                    ui.add_space(8.0);
                    for c in ["AT BRAIN - Aaj, Missed", "Poster Wala - Kal, Outgoing", "Festival Wala - Kal, Incoming"] { ui.label(c); ui.add_space(4.0); }
                }
                if self.tab == Tab::Contacts {
                    ui.label(egui::RichText::new("Contacts").size(20.0).strong());
                    ui.add_space(8.0);
                    ui.label("Contact Search Karo:");
                    ui.text_edit_singleline(&mut self.contact_search);
                    ui.add_space(8.0);
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new("Naya Contact Add Karo:").strong());
                        ui.label("Naam:"); ui.text_edit_singleline(&mut self.new_contact_name);
                        ui.label("Number:"); ui.text_edit_singleline(&mut self.new_contact_number);
                        if ui.add_sized([f32::INFINITY, 42.0], egui::Button::new(egui::RichText::new("Contact Add Karo").color(egui::Color32::WHITE).strong()).fill(main)).clicked() {
                            if !self.new_contact_name.is_empty() && !self.new_contact_number.is_empty() {
                                self.contacts.push(Contact { name: self.new_contact_name.clone(), number: self.new_contact_number.clone() });
                                self.call_msg = format!("{} Add Ho Gaya!", self.new_contact_name);
                                self.new_contact_name.clear(); self.new_contact_number.clear();
                            } else { self.call_msg = "Naam + Number Dono Daalo!".to_string(); }
                        }
                    });
                    ui.label(egui::RichText::new(&self.call_msg).strong().color(main));
                    ui.add_space(8.0);
                    ui.label(format!("Total Contacts: {}", self.contacts.len()));
                    let list = self.contacts.clone();
                    let mut open_chat = String::new(); let mut call_num = String::new(); let mut call_name = String::new(); let mut del_idx: Option<usize> = None;
                    for (i, c) in list.iter().enumerate() {
                        if !self.contact_search.is_empty() && !c.name.to_lowercase().contains(&self.contact_search.to_lowercase()) { continue; }
                        ui.add_space(6.0);
                        ui.group(|ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| { ui.label(egui::RichText::new(&c.name).strong()); ui.label(&c.number); });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("Delete").clicked() { del_idx = Some(i); }
                                    if ui.button("Call").clicked() { call_num = c.number.clone(); call_name = c.name.clone(); }
                                    if ui.button("Chat").clicked() { open_chat = c.name.clone(); }
                                });
                            });
                        });
                    }
                    if !open_chat.is_empty() { self.selected_chat = open_chat; self.call_msg.clear(); }
                    if !call_num.is_empty() { self.call_msg = format!("{} ({}) ko Call lag rahi hai...", call_name, call_num); }
                    if let Some(i) = del_idx { if i < self.contacts.len() { let n = self.contacts[i].name.clone(); self.contacts.remove(i); self.call_msg = format!("{} Delete Ho Gaya!", n); } }
                }
            });
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);
    // SCREEN AUTO - Har phone me khud adjust hoga
    options.viewport = egui::ViewportBuilder::default().with_fullscreen(true).with_maximized(true);
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_cc| Ok(Box::new(MyApp::default()) as Box<dyn eframe::App>)));
}
#[cfg(not(target_os = "android"))]
fn main() {
    let mut options = eframe::NativeOptions::default();
    options.viewport = egui::ViewportBuilder::default().with_fullscreen(true).with_maximized(true);
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_cc| Ok(Box::new(MyApp::default()) as Box<dyn eframe::App>)));
}
