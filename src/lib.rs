// AT World Matter - RUST VERSION - Acode wala HTML ab Rust me
// Cargo.toml me ye hona chahiye:
// eframe = "0.31", egui = "0.31", android-activity = "0.6"

use eframe::egui;
use std::time::{Instant, Duration};

#[derive(Clone, PartialEq)]
struct Msg { name: String, text: String, time: String, tick: String, expire_at: Option<Instant> }

#[derive(Clone, Copy, PartialEq)]
enum Screen { Home, Chat, Tools, Brain, Tijori, Call, CallsList }

struct MyApp {
    screen: Screen,
    my_name: String,
    contacts: Vec<(String, String, String, String, String, String)>, // emoji, name, last, time, count, status
    selected_chat: String, selected_emoji: String, selected_status: String,
    messages: Vec<Msg>,
    msg_input: String, search: String,
    dept: String, prob: String, email_out: String,
    chhaya_on: bool,
    tijori: Vec<String>,
    snack: String, snack_at: Instant,
    show_menu: bool,
    call_name: String, is_video: bool, call_start: Instant,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            screen: Screen::Home,
            my_name: "Anuj Tripathi".to_string(),
            contacts: vec![
                ("🧠".into(), "AT BRAIN".into(), "WASM + RAKSHAK + SECURE active".into(), "12:58".into(), "3".into(), "WASM + RAKSHAK + SECURE active - online".into()),
                ("🌍".into(), "AT World Mater".into(), "Welcome Anuj! WASM + RAKSHAK".into(), "12:50".into(), "1".into(), "online".into()),
                ("🖼️".into(), "Poster Studio".into(), "✓✓ Poster exported".into(), "11:30".into(), "".into(), "online".into()),
                ("🌐".into(), "Online AT".into(), "typing... WASM + SECURE".into(), "11:15".into(), "5".into(), "typing...".into()),
                ("📷".into(), "Camera".into(), "✓✓ Photo captured".into(), "10:20".into(), "".into(), "online".into()),
                ("🖼️".into(), "Gallery".into(), "12 images - Secure".into(), "09:50".into(), "".into(), "online".into()),
                ("👤".into(), "Contacts".into(), "Anuj Tripathi - Gomti Nagar".into(), "Yesterday".into(), "".into(), "online".into()),
                ("📞".into(), "Call Logs".into(), "↙ Missed voice call - 2".into(), "Yesterday".into(), "2".into(), "online".into()),
                ("🎙️".into(), "Voice Notes".into(), "🎤 0:24 voice - Rakshak OK".into(), "Yesterday".into(), "".into(), "online".into()),
                ("💾".into(), "Downloads".into(), "AT_Banner.png - WASM SECURE".into(), "Monday".into(), "".into(), "online".into()),
                ("🔗".into(), "Share".into(), "Shared to 3 groups - SECURE".into(), "Monday".into(), "".into(), "online".into()),
            ],
            selected_chat: String::new(), selected_emoji: "🧠".into(), selected_status: "online".into(),
            messages: vec![],
            msg_input: String::new(), search: String::new(),
            dept: "Jal Vibhag Lucknow".into(), prob: String::new(), email_out: String::new(),
            chhaya_on: false, tijori: vec![],
            snack: String::new(), snack_at: Instant::now(),
            show_menu: false,
            call_name: String::new(), is_video: false, call_start: Instant::now(),
        }
    }
}

impl MyApp {
    fn green(&self) -> egui::Color32 { egui::Color32::from_rgb(7, 94, 84) } // #075E54 - HTML wala hi
    fn btn_green(&self) -> egui::Color32 { egui::Color32::from_rgb(37, 211, 102) } // #25D366
    fn snack_show(&mut self, t: &str) { self.snack = t.to_string(); self.snack_at = Instant::now(); }
    fn open_chat(&mut self, name: String, emoji: String, status: String) {
        self.selected_chat = name.clone(); self.selected_emoji = emoji; self.selected_status = status;
        if self.messages.is_empty() {
            self.messages = vec![Msg{name: name.clone(), text: "Welcome Anuj! AT World Mater v1.3 - WASM Active hai!".into(), time: "12:50".into(), tick: "".into(), expire_at: None}];
        }
        self.screen = Screen::Chat;
    }
    fn clean_expired(&mut self) {
        let now = Instant::now();
        let before = self.messages.len();
        self.messages.retain(|m| m.expire_at.map(|e| e > now).unwrap_or(true));
        if self.messages.len() != before { self.snack_show("👻 Chhaya Msg gayab ho gaya!"); }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::light());
        let green = self.green(); let btn_green = self.btn_green();
        self.clean_expired();
        ctx.request_repaint_after(Duration::from_millis(500));
        if !self.snack.is_empty() && self.snack_at.elapsed() > Duration::from_secs(3) { self.snack.clear(); }

        // ===== CALL SCREEN - HTML wali s7 =====
        if self.screen == Screen::Call {
            let cname = self.call_name.clone(); let is_vid = self.is_video; let secs = self.call_start.elapsed().as_secs();
            egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::from_rgb(20,20,20))).show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(100.0);
                    ui.label(egui::RichText::new(if is_vid {"VIDEO CALL"} else {"VOICE CALL"}).size(28.0).color(egui::Color32::WHITE));
                    ui.label(egui::RichText::new(&cname).strong().size(26.0).color(egui::Color32::WHITE));
                    ui.label(egui::RichText::new(format!("{:02}:{:02} - RAKSHAK Logged", secs/60, secs%60)).color(egui::Color32::GRAY));
                    ui.add_space(40.0);
                    ui.horizontal(|ui| {
                        if ui.add_sized([70.0,50.0], egui::Button::new("🔇")).clicked() { self.snack_show("Mute kiya"); }
                        if ui.add_sized([70.0,50.0], egui::Button::new("🔊")).clicked() { self.snack_show("Speaker ON"); }
                        if ui.add_sized([70.0,50.0], egui::Button::new(egui::RichText::new("CUT").color(egui::Color32::WHITE)).fill(egui::Color32::RED)).clicked() {
                            self.screen = Screen::Home; self.snack_show("Call khatam - Rakshak Logged");
                        }
                    });
                    if !self.snack.is_empty() { ui.label(egui::RichText::new(&self.snack).color(egui::Color32::WHITE)); }
                });
            });
            return;
        }

        // ===== CHAT SCREEN - HTML wali s2 =====
        if self.screen == Screen::Chat {
            let cname = self.selected_chat.clone(); let cemoji = self.selected_emoji.clone(); let cstatus = self.selected_status.clone();
            egui::TopBottomPanel::top("chat_top").exact_height(56.0).frame(egui::Frame::new().fill(green).inner_margin(egui::Margin{left:8, right:8, top:8, bottom:8})).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button(egui::RichText::new("←").size(20.0).color(egui::Color32::WHITE)).clicked() { self.screen = Screen::Home; }
                    ui.label(egui::RichText::new(&cemoji).size(22.0));
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&cname).strong().size(16.0).color(egui::Color32::WHITE));
                        ui.label(egui::RichText::new(&cstatus).size(11.0).color(egui::Color32::WHITE));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(egui::RichText::new("📞").color(egui::Color32::WHITE)).clicked() { self.call_name = cname.clone(); self.is_video = false; self.call_start = Instant::now(); self.screen = Screen::Call; }
                        if ui.button(egui::RichText::new("📹").color(egui::Color32::WHITE)).clicked() { self.call_name = cname.clone(); self.is_video = true; self.call_start = Instant::now(); self.screen = Screen::Call; }
                        let txt = if self.chhaya_on { "👻 ON" } else { "👻" };
                        if ui.button(egui::RichText::new(txt).color(egui::Color32::WHITE)).clicked() { self.chhaya_on = !self.chhaya_on; self.snack_show(if self.chhaya_on {"👻 Chhaya ON - 10 sec me gayab"} else {"👻 Chhaya OFF"}); }
                    });
                });
            });
            egui::TopBottomPanel::bottom("chat_input").exact_height(68.0).frame(egui::Frame::new().fill(egui::Color32::from_rgb(240,240,240)).inner_margin(6.0)).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("😊");
                    ui.add(egui::TextEdit::singleline(&mut self.msg_input).hint_text("Message - WASM + RAKSHAK Nazar").desired_width(200.0));
                    ui.label("📎 📷");
                    if ui.add_sized([48.0, 40.0], egui::Button::new(egui::RichText::new("➤").color(egui::Color32::WHITE)).fill(btn_green).corner_radius(24.0)).clicked() {
                        let t = self.msg_input.trim().to_string();
                        if !t.is_empty() {
                            if t.to_lowercase().contains("gali") || t.to_lowercase().contains("porn") { self.snack_show("⚠️ RAKSHAK WARNING: Galat content roka!"); }
                            else {
                                let exp = if self.chhaya_on { Some(Instant::now() + Duration::from_secs(10)) } else { None };
                                self.messages.push(Msg{name: self.my_name.clone(), text: t.clone(), time: "Abhi".into(), tick: "✓✓".into(), expire_at: exp});
                                self.msg_input.clear();
                                let reply_exp = if self.chhaya_on { Some(Instant::now() + Duration::from_secs(10)) } else { None };
                                let reply = format!("🧠 AT BRAIN (WASM+RAKSHAK+SECURE): {} - Phone Test OK!", t);
                                self.messages.push(Msg{name: "AT BRAIN".into(), text: reply, time: "Abhi".into(), tick: "".into(), expire_at: reply_exp});
                            }
                        }
                    }
                });
                if !self.snack.is_empty() { ui.label(egui::RichText::new(&self.snack).size(11.0).color(green)); }
            });
            egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::from_rgb(229,221,213))).show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label(egui::RichText::new("🔒 Messages are WASM + RAKSHAK + SECURE").size(11.0).color(egui::Color32::GRAY));
                    let msgs = self.messages.clone();
                    for m in msgs {
                        let is_me = m.name == self.my_name;
                        let remain = m.expire_at.map(|e| e.saturating_duration_since(Instant::now()).as_secs()).unwrap_or(0);
                        ui.horizontal(|ui| {
                            if is_me { ui.add_space(50.0); }
                            egui::Frame::new().fill(if is_me { egui::Color32::from_rgb(220,248,198) } else { egui::Color32::WHITE }).corner_radius(8.0).inner_margin(8.0).show(ui, |ui| {
                                if m.expire_at.is_some() { ui.label(egui::RichText::new(format!("👻 Chhaya - {}s me gayab", remain)).size(10.0).color(egui::Color32::from_rgb(200,0,0))); }
                                ui.label(egui::RichText::new(&m.text).size(14.0));
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&m.time).size(11.0).color(egui::Color32::GRAY));
                                    if !m.tick.is_empty() { ui.label(egui::RichText::new(&m.tick).size(11.0).color(egui::Color32::from_rgb(83,189,235))); }
                                    if ui.small_button("🔒 Tijori").clicked() { self.tijori.push(m.text.clone()); self.snack_show("🔒 Tijori me save!"); }
                                });
                            });
                            if !is_me { ui.add_space(50.0); }
                        });
                        ui.add_space(6.0);
                    }
                });
            });
            return;
        }

        // ===== HOME TOP BAR - HTML wali s1 =====
        egui::TopBottomPanel::top("top").exact_height(56.0).frame(egui::Frame::new().fill(green).inner_margin(egui::Margin{left:14, right:14, top:10, bottom:8})).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("AT World Matter").strong().size(18.0).color(egui::Color32::WHITE));
                ui.label(egui::RichText::new(" WASM ").size(11.0).color(egui::Color32::WHITE).background_color(btn_green));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(egui::RichText::new("⋮").size(18.0).color(egui::Color32::WHITE)).clicked() { self.show_menu = !self.show_menu; }
                    if ui.button(egui::RichText::new("💾").color(egui::Color32::WHITE)).clicked() { self.snack_show("✅ Backup Done - WASM SECURE"); }
                });
            });
        });
        if self.screen == Screen::Home {
            egui::TopBottomPanel::top("tabs").exact_height(44.0).frame(egui::Frame::new().fill(green)).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for lbl in ["🌍", "Chats", "Status", "Calls"] {
                        if ui.add_sized([82.0, 36.0], egui::Button::new(egui::RichText::new(lbl).color(egui::Color32::WHITE)).fill(green)).clicked() {
                            if lbl == "Calls" { self.screen = Screen::CallsList; }
                            else if lbl == "Status" { self.snack_show("Status - WASM Active"); }
                        }
                    }
                });
            });
        }

        egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::WHITE)).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.show_menu && self.screen == Screen::Home {
                    if ui.button("AT World - 7 Tools").clicked() { self.screen = Screen::Tools; self.show_menu = false; }
                    if ui.button("AT Brain - Jarvis Email").clicked() { self.screen = Screen::Brain; self.show_menu = false; }
                    if ui.button("🔒 Tijori - Saved Chats").clicked() { self.screen = Screen::Tijori; self.show_menu = false; }
                    if ui.button("Profile - Anuj Tripathi 001 - WASM Active").clicked() { self.snack_show("Profile - Anuj Tripathi 001"); self.show_menu = false; }
                    ui.separator();
                }
                if !self.snack.is_empty() { ui.label(egui::RichText::new(&self.snack).color(green).strong()); }
                match self.screen {
                    Screen::Home => {
                        ui.add_space(8.0);
                        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Search chats...").desired_width(330.0));
                        ui.add_space(8.0);
                        let contacts = self.contacts.clone();
                        for c in contacts {
                            if !self.search.is_empty() && !c.1.to_lowercase().contains(&self.search.to_lowercase()) { continue; }
                            let resp = egui::Frame::new().fill(egui::Color32::WHITE).inner_margin(8.0).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&c.0).size(26.0));
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(&c.1).strong().size(16.0));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(egui::RichText::new(&c.3).size(11.0).color(egui::Color32::GRAY)); });
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(&c.2).size(13.0).color(egui::Color32::GRAY));
                                            if !c.4.is_empty() { ui.label(egui::RichText::new(format!(" {} ", c.4)).size(11.0).color(egui::Color32::WHITE).background_color(btn_green)); }
                                        });
                                    });
                                });
                            });
                            if resp.response.interact(egui::Sense::click()).clicked() { self.open_chat(c.1.clone(), c.0.clone(), c.5.clone()); }
                            ui.separator();
                        }
                    },
                    Screen::Tools => {
                        ui.label(egui::RichText::new("AT World - 7 Tools - WASM").strong().size(20.0)); ui.add_space(10.0);
                        for (t, s) in vec![("1. AT Brain - AI Chat & Jarvis Email", Screen::Brain),("2. AT Matter - Scenes - 3D View", Screen::Tools),("3. Poster Studio - Export Done", Screen::Tools),("4. Camera - Photo Captured", Screen::Tools),("5. Gallery - 12 Images", Screen::Tools),("6. Voice Notes + Call Logs + Contacts", Screen::Tools),("7. Downloads + Share + Backup", Screen::Tools)] {
                            if ui.add_sized([340.0, 44.0], egui::Button::new(t)).clicked() { if s == Screen::Brain { self.screen = s; } else { self.snack_show(&format!("{} - WASM Active!", t)); } } ui.add_space(6.0);
                        }
                        if ui.button("← Back").clicked() { self.screen = Screen::Home; }
                    },
                    Screen::Brain => {
                        ui.label(egui::RichText::new("AT Brain - Jarvis - WASM").strong().size(20.0)); ui.add_space(10.0);
                        ui.label("Department:"); ui.add(egui::TextEdit::singleline(&mut self.dept).desired_width(300.0));
                        ui.label("Problem:"); ui.add(egui::TextEdit::singleline(&mut self.prob).hint_text("Problem - Pani nahi aa raha Gomti Nagar").desired_width(300.0));
                        if ui.add_sized([300.0, 40.0], egui::Button::new("Email Banwao - Rakshak ON").fill(green)).clicked() {
                            let p = if self.prob.is_empty() { "Pani ki samasya".to_string() } else { self.prob.clone() };
                            self.email_out = format!("To: {}@gov.in\nSubject: {}\n\nRespected Sir,\n{} at Gomti Nagar, Lucknow.\nResolve in 48hrs.\n\nWASM + RAKSHAK + SECURE Active\nThanks,\nAnuj_Tripathi_001", self.dept, p, p);
                        }
                        ui.add_space(10.0); ui.label(&self.email_out);
                        if ui.button("← Back").clicked() { self.screen = Screen::Tools; }
                    },
                    Screen::Tijori => {
                        ui.label(egui::RichText::new("🔒 Tijori - Saved Chats").strong().size(20.0)); ui.add_space(8.0);
                        if self.tijori.is_empty() { ui.label("Abhi Tijori khali hai. Chat me kisi message pe Tijori dabao."); }
                        for t in self.tijori.clone() { ui.label(format!("🔒 {}", t)); ui.separator(); }
                        if ui.button("← Back").clicked() { self.screen = Screen::Home; }
                    },
                    Screen::CallsList => {
                        ui.label(egui::RichText::new("📞 Calls - Rakshak Logged").strong().size(20.0)); ui.add_space(8.0);
                        if ui.button("🧠 AT BRAIN - Missed voice call - 2").clicked() { self.call_name = "AT BRAIN".into(); self.is_video = false; self.call_start = Instant::now(); self.screen = Screen::Call; }
                        if ui.button("🌍 AT World Mater - Outgoing video call").clicked() { self.call_name = "AT World Mater".into(); self.is_video = true; self.call_start = Instant::now(); self.screen = Screen::Call; }
                        if ui.button("← Back").clicked() { self.screen = Screen::Home; }
                    },
                    _ => {}
                }
            });
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    let mut options = eframe::NativeOptions::default();
    options.viewport = egui::ViewportBuilder::default().with_inner_size([420.0, 780.0]);
    options.android_app = Some(app);
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_| Ok(Box::new(MyApp::default()))));
}
#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 780.0]), ..Default::default() };
    eframe::run_native("AT World Matter", options, Box::new(|_| Ok(Box::new(MyApp::default()))))
}
