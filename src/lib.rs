use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, PartialEq)]
struct Msg { name: String, text: String, time: String, tick: String, starred: bool }
#[derive(Clone)]
struct Contact { name: String, number: String, about: String, last_msg: String, last_time: String, unread: i32, muted: bool, blocked: bool, archived: bool }
#[derive(Clone)]
struct Community { name: String, members: String, desc: String }
#[derive(Clone)]
struct StatusItem { name: String, text: String, time: String, photo: String }
#[derive(Clone)]
struct CallItem { name: String, typ: String, time: String, duration: String, missed: bool }
#[derive(PartialEq, Clone, Copy)]
enum Tab { Chats, Updates, Communities, Calls, Settings }
#[derive(PartialEq, Clone, Copy)]
enum CTheme { Blue, Green, Purple, Orange, Pink, Red, Custom, Dark }
#[derive(PartialEq, Clone, Copy)]
enum ChatFilter { All, Unread, Starred, Archived }

struct MyApp {
    logged: bool, my_name: String, my_number: String, my_about: String, my_photo: String,
    tab: Tab, filter: ChatFilter,
    contacts: Vec<Contact>, communities: Vec<Community>, statuses: Vec<StatusItem>, calls: Vec<CallItem>,
    selected_chat: String, messages: Vec<Msg>, msg_input: String, chat_search: String,
    ai_input: String, ai_name: String, api_key: String, test_mode: bool,
    search: String, my_color: egui::Color32, theme: CTheme, call_msg: String, show_color: bool,
    new_contact_name: String, new_contact_num: String, new_contact_about: String,
    new_group_name: String, new_group_desc: String,
    my_status: String, status_photo_note: String,
    reply_to: String, show_profile: bool, show_settings_detail: String,
    notif_on: bool, dark_mode: bool, wallpaper: String, storage_used: String,
    show_archived: bool, show_starred: bool, delete_confirm: String,
    privacy_last_seen: String, privacy_photo: String, privacy_about: String,
    help_text: String, invite_link: String, delete_idx: Option<usize>,
    // 3,4,5 FIX - Naye fields
    current_attachment: String, my_status_photo: String, in_call: bool, call_name: String, call_time: i32, is_video_call: bool,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            logged: false, my_name: "Malik".to_string(), my_number: "9876543210".to_string(), my_about: "AT World Matter se hu!".to_string(), my_photo: "👤".to_string(),
            tab: Tab::Chats, filter: ChatFilter::All,
            contacts: vec![
                Contact{name:"Rahul".to_string(), number:"9876543210".to_string(), about:"Busy hu".to_string(), last_msg:"Hii Malik, kya haal hai?".to_string(), last_time:"5:30 PM".to_string(), unread:2, muted:false, blocked:false, archived:false},
                Contact{name:"Priya".to_string(), number:"9876543211".to_string(), about:"Khush raho".to_string(), last_msg:"Photo bhej diya".to_string(), last_time:"4:15 PM".to_string(), unread:0, muted:false, blocked:false, archived:false},
                Contact{name:"Aman".to_string(), number:"9876543212".to_string(), about:"Kanpur se".to_string(), last_msg:"Kal milte hai".to_string(), last_time:"2:10 PM".to_string(), unread:1, muted:true, blocked:false, archived:false},
                Contact{name:"Mummy".to_string(), number:"9876543213".to_string(), about:"Beta khana kha liya?".to_string(), last_msg:"Ghar kab aaoge?".to_string(), last_time:"1:00 PM".to_string(), unread:0, muted:false, blocked:false, archived:false},
                Contact{name:"AT AI - Tumhara AI".to_string(), number:"9000000005".to_string(), about:"Tumhara Personal AI".to_string(), last_msg:"Main tumhari madad ke liye hu!".to_string(), last_time:"12:00 PM".to_string(), unread:0, muted:false, blocked:false, archived:false},
            ],
            communities: vec![
                Community{name:"AT Family".to_string(), members:"12 members".to_string(), desc:"Family Group - Sab yahan hai".to_string()},
                Community{name:"Kanpur Friends".to_string(), members:"25 members".to_string(), desc:"Doston ka Adda".to_string()},
                Community{name:"Business Group".to_string(), members:"8 members".to_string(), desc:"Kaam ki baat yahan".to_string()},
            ],
            statuses: vec![
                StatusItem{name:"Rahul".to_string(), text:"Aaj maza aa gaya!".to_string(), time:"10 min pehle".to_string(), photo:"".to_string()},
                StatusItem{name:"Priya".to_string(), text:"New photo".to_string(), time:"1 ghanta pehle".to_string(), photo:"📷".to_string()},
                StatusItem{name:"Aman".to_string(), text:"Kanpur me ghoom rahe hai".to_string(), time:"2 ghante pehle".to_string(), photo:"".to_string()},
            ],
            calls: vec![
                CallItem{name:"Rahul".to_string(), typ:"Voice - Outgoing".to_string(), time:"Aaj, 5:30 PM".to_string(), duration:"12 min".to_string(), missed:false},
                CallItem{name:"Priya".to_string(), typ:"Video - Incoming".to_string(), time:"Kal, 8:00 PM".to_string(), duration:"25 min".to_string(), missed:false},
                CallItem{name:"Aman".to_string(), typ:"Voice - Missed".to_string(), time:"Kal, 2:00 PM".to_string(), duration:"0 min".to_string(), missed:true},
            ],
            selected_chat: String::new(), messages: vec![],
            msg_input: String::new(), chat_search: String::new(),
            ai_input: String::new(), ai_name: "AT AI".to_string(), api_key: String::new(),
            test_mode: true, search: String::new(),
            my_color: egui::Color32::from_rgb(37, 211, 102), theme: CTheme::Green,
            call_msg: String::new(), show_color: false,
            new_contact_name: String::new(), new_contact_num: String::new(), new_contact_about: String::new(),
            new_group_name: String::new(), new_group_desc: String::new(),
            my_status: String::new(), status_photo_note: String::new(),
            reply_to: String::new(), show_profile: false, show_settings_detail: String::new(),
            notif_on: true, dark_mode: false, wallpaper: "Default Green".to_string(), storage_used: "125 MB".to_string(),
            show_archived: false, show_starred: false, delete_confirm: String::new(),
            privacy_last_seen: "Sabko dikhe".to_string(), privacy_photo: "Sabko dikhe".to_string(), privacy_about: "Sabko dikhe".to_string(),
            help_text: String::new(), invite_link: "https://atworldmatter.app/invite/malik".to_string(), delete_idx: None,
            current_attachment: String::new(), my_status_photo: String::new(), in_call: false, call_name: String::new(), call_time: 0, is_video_call: false,
        }
    }
}

impl MyApp {
    fn main_color(&self) -> egui::Color32 {
        if self.dark_mode { return egui::Color32::from_rgb(37, 211, 102); }
        match self.theme {
            CTheme::Blue => egui::Color32::from_rgb(37, 99, 235),
            CTheme::Green => egui::Color32::from_rgb(37, 211, 102),
            CTheme::Purple => egui::Color32::from_rgb(147, 51, 234),
            CTheme::Orange => egui::Color32::from_rgb(249, 115, 22),
            CTheme::Pink => egui::Color32::from_rgb(236, 72, 153),
            CTheme::Red => egui::Color32::from_rgb(239, 68, 68),
            CTheme::Dark => egui::Color32::from_rgb(30, 30, 30),
            CTheme::Custom => self.my_color,
        }
    }
    fn add_test_users(&mut self) {
        self.contacts.push(Contact{name:"Jarvis - AI".to_string(), number:"9000000001".to_string(), about:"AI hu".to_string(), last_msg:"Hello Malik!".to_string(), last_time:"Abhi".to_string(), unread:1, muted:false, blocked:false, archived:false});
        self.contacts.push(Contact{name:"Chhotu - AI".to_string(), number:"9000000002".to_string(), about:"Chhotu AI".to_string(), last_msg:"Bolo kya chahiye?".to_string(), last_time:"Abhi".to_string(), unread:0, muted:false, blocked:false, archived:false});
        self.contacts.push(Contact{name:"Babu - AI".to_string(), number:"9000000003".to_string(), about:"Babu AI".to_string(), last_msg:"Arre Malik!".to_string(), last_time:"Abhi".to_string(), unread:0, muted:false, blocked:false, archived:false});
        self.call_msg = "3 Test AI Users Add Ho Gaye!".to_string();
    }
    fn bg_color(&self) -> egui::Color32 { if self.dark_mode { egui::Color32::from_rgb(18,18,18) } else { egui::Color32::from_rgb(245,245,245) } }
    fn card_color(&self) -> egui::Color32 { if self.dark_mode { egui::Color32::from_rgb(40,40,40) } else { egui::Color32::WHITE } }
    fn text_color(&self) -> egui::Color32 { if self.dark_mode { egui::Color32::WHITE } else { egui::Color32::BLACK } }
    // 6. FIX - Avatar Colour
    fn avatar_color(&self, name: &str) -> egui::Color32 {
        match name.chars().next().unwrap_or('A') {
            'R' => egui::Color32::from_rgb(255,100,100),
            'P' => egui::Color32::from_rgb(100,200,100),
            'A' => egui::Color32::from_rgb(100,150,255),
            'M' => egui::Color32::from_rgb(255,180,0),
            'J' => egui::Color32::from_rgb(180,100,255),
            'C' => egui::Color32::from_rgb(0,180,180),
            'B' => egui::Color32::from_rgb(255,100,180),
            _ => egui::Color32::from_rgb(150,100,255),
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1 + 7 FIX - Kaale Box + Dark Mode
        if self.dark_mode { ctx.set_visuals(egui::Visuals::dark()); } else { ctx.set_visuals(egui::Visuals::light()); }
        let main = self.main_color();
        let bg = self.bg_color();
        let card = self.card_color();
        let txt = self.text_color();

        // 5 FIX - Call Screen
        if self.in_call {
            let cname = self.call_name.clone();
            let is_vid = self.is_video_call;
            let ctime = self.call_time;
            egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::from_rgb(20,20,20))).show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(100.0);
                    ui.label(egui::RichText::new(if is_vid {"📹"} else {"📞"}).size(70.0));
                    ui.label(egui::RichText::new(&cname).strong().size(28.0).color(egui::Color32::WHITE));
                    ui.label(egui::RichText::new(if is_vid {"Video Call..."} else {"Voice Call..."}).size(14.0).color(egui::Color32::GRAY));
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(format!("{:02}:{:02}", ctime/60, ctime%60)).size(22.0).color(egui::Color32::WHITE));
                    ui.add_space(40.0);
                    ui.horizontal_centered(|ui| {
                        if ui.add_sized([60.0,60.0], egui::Button::new("🔇")).clicked() { self.call_msg = "Mute kiya".to_string(); }
                        if ui.add_sized([60.0,60.0], egui::Button::new("🔊")).clicked() { self.call_msg = "Speaker ON".to_string(); }
                        if ui.add_sized([70.0,60.0], egui::Button::new(egui::RichText::new("🔴").size(22.0))).fill(egui::Color32::RED)).clicked() {
                            self.in_call = false; self.call_msg = format!("{} se call khatam - {} sec", cname, ctime);
                        }
                    });
                });
            });
            ctx.request_repaint_after(std::time::Duration::from_millis(1000));
            self.call_time += 1;
            return;
        }

        if !self.logged {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(bg)).show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(80.0);
                    ui.label(egui::RichText::new("💬").size(70.0));
                    ui.label(egui::RichText::new("AT World Matter").strong().size(32.0).color(main));
                    ui.label(egui::RichText::new("WhatsApp jaisa - Apna App").size(14.0).color(egui::Color32::GRAY));
                    ui.add_space(20.0);
                    ui.label("Apna Naam:");
                    ui.add(egui::TextEdit::singleline(&mut self.my_name).hint_text("Jaise - Malik").desired_width(280.0));
                    ui.add_space(8.0);
                    ui.label("Apna Number:");
                    ui.add(egui::TextEdit::singleline(&mut self.my_number).hint_text("9876543210").desired_width(280.0));
                    ui.add_space(8.0);
                    ui.label("About:");
                    ui.add(egui::TextEdit::singleline(&mut self.my_about).hint_text("Apne baare me...").desired_width(280.0));
                    ui.add_space(14.0);
                    if ui.add_sized([280.0, 48.0], egui::Button::new(egui::RichText::new("SKIP - ANDAR JAO").color(egui::Color32::WHITE).strong()).fill(main)).clicked() {
                        if self.my_name.trim().is_empty() { self.my_name = "Malik".to_string(); }
                        self.logged = true;
                    }
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("No OTP, No Number Verify - Direct Andar").size(12.0).color(egui::Color32::GRAY));
                });
            });
            return;
        }
        // 2 FIX - Top Bar Chhota 82 -> 62, Bottom 82 -> 66
        egui::TopBottomPanel::top("top_bar").exact_height(62.0).frame(egui::Frame::new().fill(main).inner_margin(egui::Margin{left:14, right:14, top:10, bottom:8})).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("AT World Matter").strong().size(20.0).color(egui::Color32::WHITE));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(egui::RichText::new("⋮").size(20.0).color(egui::Color32::WHITE)).clicked() { self.tab = Tab::Settings; }
                    if ui.button(egui::RichText::new("🔍").size(18.0).color(egui::Color32::WHITE)).clicked() { self.tab = Tab::Chats; }
                    if ui.button(egui::RichText::new("📷").size(18.0).color(egui::Color32::WHITE)).clicked() { self.tab = Tab::Updates; }
                    if ui.button(egui::RichText::new("🎨").size(18.0).color(egui::Color32::WHITE)).clicked() { self.show_color = !self.show_color; }
                    if ui.button(egui::RichText::new("👤").size(18.0).color(egui::Color32::WHITE)).clicked() { self.show_profile = !self.show_profile; }
                });
            });
        });
        if self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("tab_bar").exact_height(66.0).frame(egui::Frame::new().fill(card).inner_margin(egui::Margin{left:6, right:6, top:6, bottom:6})).show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    for (t, icon, label, badge) in [(Tab::Chats,"💬","Chats", self.contacts.iter().map(|c| c.unread).sum::<i32>()),(Tab::Updates,"🔄","Updates", 3),(Tab::Communities,"👥","Communities", 0),(Tab::Calls,"📞","Calls", 1)] {
                        let sel = self.tab == t;
                        ui.vertical(|ui| {
                            let btn_txt = if badge > 0 { format!("{} ({})\n{}", icon, badge, label) } else { format!("{}\n{}", icon, label) };
                            if ui.add_sized([82.0, 44.0], egui::Button::new(egui::RichText::new(btn_txt).size(11.0).strong().color(if sel {main} else {egui::Color32::GRAY})).fill(if sel {egui::Color32::from_rgb(220,248,198)} else {card})).clicked() { self.tab = t; }
                        });
                    }
                });
            });
        }
        if !self.selected_chat.is_empty() {
            let chat_name = self.selected_chat.clone();
            let av_col = self.avatar_color(&chat_name);
            let av_init = chat_name.chars().next().unwrap_or('A').to_string();
            egui::TopBottomPanel::top("chat_top").exact_height(60.0).frame(egui::Frame::new().fill(card).inner_margin(egui::Margin{left:10, right:10, top:8, bottom:6})).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("⬅").clicked() { self.selected_chat.clear(); self.call_msg.clear(); self.reply_to.clear(); }
                    // 6 FIX - Avatar
                    ui.label(egui::RichText::new(format!("● {}", av_init)).size(28.0).color(av_col));
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&chat_name).strong().size(17.0).color(txt));
                        ui.label(egui::RichText::new("online").size(11.0).color(egui::Color32::GREEN));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("📞").clicked() { self.in_call = true; self.call_name = chat_name.clone(); self.call_time = 0; self.is_video_call = false; }
                        if ui.button("📹").clicked() { self.in_call = true; self.call_name = chat_name.clone(); self.call_time = 0; self.is_video_call = true; }
                    });
                });
            });
            egui::TopBottomPanel::bottom("chat_input").exact_height(88.0).frame(egui::Frame::new().fill(card).inner_margin(egui::Margin{left:8, right:8, top:6, bottom:8})).show(ctx, |ui| {
                if !self.reply_to.is_empty() { ui.horizontal(|ui| { ui.label(egui::RichText::new(format!("Reply: {}", self.reply_to)).size(11.0).color(main)); if ui.button("X").clicked() { self.reply_to.clear(); } }); }
                // 3 FIX - Attachment dikhao
                if !self.current_attachment.is_empty() { ui.label(egui::RichText::new(format!("📎 Attached: {}  [X hatane ke liye dabao]", self.current_attachment)).size(11.0).color(main)); }
                ui.horizontal(|ui| {
                    if ui.button("😊").clicked() { self.msg_input += "😊"; }
                    // 3 FIX - Photo / Video / Document
                    if ui.button("📎").clicked() { self.current_attachment = "Photo_1.jpg".to_string(); self.call_msg = "📎 Photo chuna gaya! Ab Send dabao".to_string(); }
                    ui.add(egui::TextEdit::singleline(&mut self.msg_input).hint_text("Message...").desired_width(150.0));
                    if ui.button("📷").clicked() { self.current_attachment = "Camera_Photo.jpg".to_string(); self.call_msg = "📷 Camera Photo liya gaya!".to_string(); }
                    if ui.add_sized([42.0, 38.0], egui::Button::new(egui::RichText::new("➤").size(18.0).color(egui::Color32::WHITE).strong()).fill(main)).clicked() && (!self.msg_input.trim().is_empty() || !self.current_attachment.is_empty()) {
                        let mut t = if self.reply_to.is_empty() { self.msg_input.clone() } else { format!("Reply: {}", self.msg_input) };
                        if !self.current_attachment.is_empty() { if !t.is_empty() { t = format!("{} \n📷 {}", t, self.current_attachment); } else { t = format!("📷 Photo/Video: {}", self.current_attachment); } self.current_attachment.clear(); }
                        self.msg_input.clear(); self.reply_to.clear();
                        self.messages.push(Msg{name: self.my_name.clone(), text: t, time: "Abhi".to_string(), tick: "✓✓".to_string(), starred: false});
                    }
                });
                if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).size(11.0).color(main)); }
            });
            egui::CentralPanel::default().frame(egui::Frame::new().fill(bg)).show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.horizontal(|ui| { ui.label("Chat Search:"); ui.add(egui::TextEdit::singleline(&mut self.chat_search).hint_text("Dhundo...").desired_width(150.0)); });
                    ui.add_space(6.0);
                    // AI JAGAH - Jaisi thi waisi rakhi hai, baad me asli AI lagega
                    egui::Frame::new().fill(if self.dark_mode {egui::Color32::from_rgb(50,50,50)} else {egui::Color32::from_rgb(240, 253, 244)}).corner_radius(12.0).inner_margin(10.0).show(ui, |ui| {
                        ui.label(egui::RichText::new(format!("🤖 {} - Tumhari Chat me", self.ai_name)).strong().color(main).size(15.0));
                        ui.label("AI se pucho, wish banao, translate karo.");
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.ai_input).hint_text("AI se pucho...").desired_width(170.0));
                            if ui.button("AI PUCHO").clicked() && !self.ai_input.trim().is_empty() {
                                let q = self.ai_input.clone(); self.ai_input.clear();
                                let an = self.ai_name.clone();
                                self.messages.push(Msg{name: self.my_name.clone(), text: q.clone(), time:"Abhi".to_string(), tick:"✓✓".to_string(), starred:false});
                                let ans = if self.api_key.trim().is_empty() { format!("Testing Mode! Tumne pucha: '{}'", q) } else { format!("Real AI ON! Sawal: '{}'", q) };
                                self.messages.push(Msg{name: an, text: ans, time:"Abhi".to_string(), tick:"".to_string(), starred:false});
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Festival Wish").clicked() { let an = self.ai_name.clone(); self.messages.push(Msg{name: an, text: format!("{} ki taraf se - {} ko pyaar!", self.my_name, self.selected_chat), time:"Abhi".to_string(), tick:"".to_string(), starred:false}); }
                            if ui.button("Translate").clicked() { let an = self.ai_name.clone(); self.messages.push(Msg{name: an, text: "How are you? = Tum kaise ho?".to_string(), time:"Abhi".to_string(), tick:"".to_string(), starred:false}); }
                        });
                    });
                    ui.add_space(8.0);
                    if self.messages.is_empty() { ui.label("Koi message nahi hai. Pehla message bhejo!"); }
                    let msgs = self.messages.clone();
                    for (idx, m) in msgs.iter().enumerate() {
                        if !self.chat_search.is_empty() && !m.text.to_lowercase().contains(&self.chat_search.to_lowercase()) { continue; }
                        let is_me = m.name == self.my_name;
                        ui.vertical(|ui| {
                            egui::Frame::new().fill(if is_me { egui::Color32::from_rgb(220,248,198) } else if self.dark_mode {egui::Color32::from_rgb(55,55,55)} else { egui::Color32::WHITE }).corner_radius(12.0).inner_margin(10.0).show(ui, |ui| {
                                ui.label(egui::RichText::new(&m.name).size(11.0).strong().color(main));
                                ui.label(egui::RichText::new(&m.text).size(15.0).color(if self.dark_mode && !is_me {egui::Color32::WHITE} else {egui::Color32::BLACK}));
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&m.time).size(10.0).color(egui::Color32::GRAY));
                                    if !m.tick.is_empty() { ui.label(egui::RichText::new(&m.tick).size(10.0).color(egui::Color32::from_rgb(37,99,235))); }
                                    if m.starred { ui.label("⭐"); }
                                });
                                ui.horizontal(|ui| {
                                    if ui.small_button("Reply").clicked() { self.reply_to = m.text.clone(); }
                                    if ui.small_button("Star").clicked() { if let Some(mm) = self.messages.get_mut(idx) { mm.starred = !mm.starred; } }
                                    if ui.small_button("Forward").clicked() { self.call_msg = format!("Forward: {}", m.text); }
                                    if ui.small_button("Delete").clicked() { self.delete_idx = Some(idx); }
                                });
                            });
                        });
                        ui.add_space(6.0);
                    }
                    if let Some(di) = self.delete_idx.take() { if di < self.messages.len() { self.messages.remove(di); } }
                });
            });
            return;
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(bg)).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.show_profile {
                    egui::Frame::new().fill(card).corner_radius(12.0).inner_margin(12.0).show(ui, |ui| {
                        ui.label(egui::RichText::new("Meri Profile").strong().size(18.0).color(txt));
                        // 6 FIX - Meri Photo Avatar
                        let my_init = self.my_name.chars().next().unwrap_or('M').to_string();
                        ui.label(egui::RichText::new(format!("● {}", my_init)).size(50.0).color(self.avatar_color(&self.my_name)));
                        ui.label("Naam:"); ui.add(egui::TextEdit::singleline(&mut self.my_name).desired_width(260.0));
                        ui.label("Number:"); ui.add(egui::TextEdit::singleline(&mut self.my_number).desired_width(260.0));
                        ui.label("About:"); ui.add(egui::TextEdit::singleline(&mut self.my_about).desired_width(260.0));
                        if ui.button("Band Karo").clicked() { self.show_profile = false; }
                    });
                    ui.add_space(8.0);
                }
                if self.show_color {
                    egui::Frame::new().fill(if self.dark_mode {egui::Color32::from_rgb(50,50,50)} else {egui::Color32::from_rgb(240,253,244)}).corner_radius(12.0).inner_margin(12.0).show(ui, |ui| {
                        ui.label(egui::RichText::new("Apna Colour Chuno").strong().size(16.0).color(txt));
                        ui.horizontal_wrapped(|ui| {
                            for (th, lbl, col) in [(CTheme::Blue,"Blue",egui::Color32::from_rgb(37,99,235)),(CTheme::Green,"Green",egui::Color32::from_rgb(37,211,102)),(CTheme::Purple,"Purple",egui::Color32::from_rgb(147,51,234)),(CTheme::Orange,"Orange",egui::Color32::from_rgb(249,115,22)),(CTheme::Pink,"Pink",egui::Color32::from_rgb(236,72,153)),(CTheme::Red,"Red",egui::Color32::from_rgb(239,68,68))] {
                                if ui.add_sized([52.0, 32.0], egui::Button::new(lbl).fill(col)).clicked() { self.theme = th; }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Custom:"); if ui.color_edit_button_srgba(&mut self.my_color).clicked() { self.theme = CTheme::Custom; }
                            if ui.button("Custom Lagao").clicked() { self.theme = CTheme::Custom; }
                            if ui.button("Band").clicked() { self.show_color = false; }
                        });
                        ui.checkbox(&mut self.dark_mode, "Dark Mode ON / OFF");
                    });
                    ui.add_space(8.0);
                }
                if !self.call_msg.is_empty() { ui.label(egui::RichText::new(&self.call_msg).color(main).strong()); ui.add_space(6.0); }
                match self.tab {
                    Tab::Chats => {
                        ui.label(egui::RichText::new("Chats").strong().size(22.0).color(txt));
                        ui.add_space(4.0);
                        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Search Chats...").desired_width(280.0));
                        ui.add_space(6.0);
                        ui.horizontal(|ui| { for (f, lbl) in [(ChatFilter::All,"All"),(ChatFilter::Unread,"Unread"),(ChatFilter::Starred,"Starred"),(ChatFilter::Archived,"Archived")] { if ui.button(lbl).clicked() { self.filter = f; } } });
                        ui.add_space(8.0);
                        egui::Frame::new().fill(card).corner_radius(10.0).inner_margin(10.0).show(ui, |ui| {
                            ui.label(egui::RichText::new("Naya Contact Add Karo").strong().color(txt));
                            ui.add(egui::TextEdit::singleline(&mut self.new_contact_name).hint_text("Naam").desired_width(260.0));
                            ui.add(egui::TextEdit::singleline(&mut self.new_contact_num).hint_text("Number").desired_width(260.0));
                            ui.add(egui::TextEdit::singleline(&mut self.new_contact_about).hint_text("About").desired_width(260.0));
                            if ui.button("Add Karo").clicked() && !self.new_contact_name.trim().is_empty() {
                                self.contacts.push(Contact{name: self.new_contact_name.clone(), number: if self.new_contact_num.is_empty() {"0000000000".to_string()} else {self.new_contact_num.clone()}, about: if self.new_contact_about.is_empty() {"Hi!".to_string()} else {self.new_contact_about.clone()}, last_msg:"Naya Contact".to_string(), last_time:"Abhi".to_string(), unread:0, muted:false, blocked:false, archived:false});
                                self.new_contact_name.clear(); self.new_contact_num.clear(); self.new_contact_about.clear();
                                self.call_msg = "Contact Add Ho Gaya!".to_string();
                            }
                        });
                        ui.add_space(8.0);
                        let mut to_delete: Option<usize> = None;
                        let mut to_block: Option<usize> = None;
                        let mut to_mute: Option<usize> = None;
                        let mut to_archive: Option<usize> = None;
                        let mut open_chat: Option<String> = None;
                        let mut open_last: String = String::new();
                        for (ci, c) in self.contacts.clone().iter().enumerate() {
                            if !self.search.is_empty() && !c.name.to_lowercase().contains(&self.search.to_lowercase()) { continue; }
                            if self.filter == ChatFilter::Unread && c.unread == 0 { continue; }
                            if self.filter == ChatFilter::Archived && !c.archived { continue; }
                            if self.filter == ChatFilter::All && c.archived { continue; }
                            if c.blocked { continue; }
                            let acol = self.avatar_color(&c.name);
                            let ainit = c.name.chars().next().unwrap_or('A').to_string();
                            egui::Frame::new().fill(card).corner_radius(10.0).inner_margin(10.0).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("● {}", ainit)).size(34.0).color(acol));
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(&c.name).strong().size(16.0).color(txt));
                                        ui.label(egui::RichText::new(&c.about).size(11.0).color(egui::Color32::GRAY));
                                        ui.label(egui::RichText::new(format!("{} - {}", c.last_msg, c.last_time)).size(12.0).color(egui::Color32::GRAY));
                                    });
                                });
                                ui.horizontal(|ui| {
                                    if ui.button("Chat").clicked() { open_chat = Some(c.name.clone()); open_last = c.last_msg.clone(); }
                                    if ui.button("Call").clicked() { self.in_call = true; self.call_name = c.name.clone(); self.call_time = 0; self.is_video_call = false; }
                                    if ui.button(if c.muted {"Unmute"} else {"Mute"}).clicked() { to_mute = Some(ci); }
                                    if ui.button("Archive").clicked() { to_archive = Some(ci); }
                                    if ui.button("Block").clicked() { to_block = Some(ci); }
                                    if ui.button("Delete").clicked() { to_delete = Some(ci); }
                                });
                            });
                            ui.add_space(6.0);
                        }
                        if let Some(i) = to_delete { if i < self.contacts.len() { self.contacts.remove(i); } }
                        if let Some(i) = to_block { if let Some(cc) = self.contacts.get_mut(i) { cc.blocked = true; } }
                        if let Some(i) = to_mute { if let Some(cc) = self.contacts.get_mut(i) { cc.muted = !cc.muted; } }
                        if let Some(i) = to_archive { if let Some(cc) = self.contacts.get_mut(i) { cc.archived = !cc.archived; } }
                        if let Some(n) = open_chat { self.selected_chat = n.clone(); self.messages = vec![Msg{name: n.clone(), text: open_last.clone(), time: "Abhi".to_string(), tick: "".to_string(), starred:false}]; }
                    },
                    Tab::Updates => {
                        ui.label(egui::RichText::new("Updates - Status").strong().size(22.0).color(txt));
                        ui.add_space(8.0);
                        egui::Frame::new().fill(card).corner_radius(12.0).inner_margin(10.0).show(ui, |ui| {
                            ui.label(egui::RichText::new("Mera Status").strong().size(16.0).color(txt));
                            ui.add(egui::TextEdit::singleline(&mut self.my_status).hint_text("Aaj kya soch rahe ho?").desired_width(260.0));
                            ui.horizontal(|ui| {
                                // 4 FIX - Photo Status
                                if ui.button("🖼️ Photo Chuno").clicked() { self.my_status_photo = "📷 Status_Photo.jpg".to_string(); self.call_msg = "Photo Status chuna gaya!".to_string(); }
                                if !self.my_status_photo.is_empty() { ui.label(egui::RichText::new(format!("📷 {}", self.my_status_photo)).size(11.0).color(main)); }
                            });
                            if ui.button("Status Lagao").clicked() && (!self.my_status.trim().is_empty() || !self.my_status_photo.is_empty()) {
                                let t = if self.my_status.is_empty() { format!("📷 {}", self.my_status_photo) } else if !self.my_status_photo.is_empty() { format!("{} \n📷 {}", self.my_status, self.my_status_photo) } else { self.my_status.clone() };
                                self.statuses.push(StatusItem{name: "Mera Status".to_string(), text: t, time:"Abhi".to_string(), photo: self.my_status_photo.clone()});
                                self.my_status.clear(); self.my_status_photo.clear(); self.call_msg = "Status Lag Gaya!".to_string();
                            }
                        });
                        ui.add_space(10.0);
                        for s in self.statuses.clone() {
                            egui::Frame::new().fill(card).corner_radius(10.0).inner_margin(10.0).show(ui, |ui| {
                                ui.label(egui::RichText::new(&s.name).strong().color(txt));
                                ui.label(&s.text);
                                if !s.photo.is_empty() { ui.label(egui::RichText::new(format!("🖼️ Photo: {}", s.photo)).color(main)); }
                                ui.label(egui::RichText::new(&s.time).size(11.0).color(egui::Color32::GRAY));
                            });
                            ui.add_space(6.0);
                        }
                    },
                    Tab::Communities => {
                        ui.label(egui::RichText::new("Communities").strong().size(22.0).color(txt));
                        ui.add_space(8.0);
                        egui::Frame::new().fill(card).corner_radius(12.0).inner_margin(10.0).show(ui, |ui| {
                            ui.label(egui::RichText::new("Nayi Community Banao").strong().color(txt));
                            ui.add(egui::TextEdit::singleline(&mut self.new_group_name).hint_text("Group ka naam").desired_width(260.0));
                            ui.add(egui::TextEdit::singleline(&mut self.new_group_desc).hint_text("Group ke baare me").desired_width(260.0));
                            if ui.button("Group Banao").clicked() && !self.new_group_name.trim().is_empty() {
                                self.communities.push(Community{name: self.new_group_name.clone(), members:"1 member - Tum Admin ho".to_string(), desc: self.new_group_desc.clone()});
                                self.new_group_name.clear(); self.new_group_desc.clear();
                            }
                        });
                        ui.add_space(10.0);
                        for g in self.communities.clone() {
                            egui::Frame::new().fill(card).corner_radius(10.0).inner_margin(10.0).show(ui, |ui| {
                                ui.label(egui::RichText::new(&g.name).strong().size(16.0).color(txt));
                                ui.label(&g.members);
                                ui.label(&g.desc);
                                if ui.button("Kholo").clicked() { self.selected_chat = g.name.clone(); self.messages.clear(); }
                            });
                            ui.add_space(6.0);
                        }
                    },
                    Tab::Calls => {
                        ui.label(egui::RichText::new("Calls").strong().size(22.0).color(txt));
                        ui.add_space(8.0);
                        for cl in self.calls.clone() {
                            egui::Frame::new().fill(card).corner_radius(10.0).inner_margin(10.0).show(ui, |ui| {
                                ui.label(egui::RichText::new(&cl.name).strong().color(if cl.missed {egui::Color32::RED} else {txt}));
                                ui.label(format!("{} - {} - {}", cl.typ, cl.time, cl.duration));
                                if ui.button("Call").clicked() { self.in_call = true; self.call_name = cl.name.clone(); self.call_time = 0; self.is_video_call = cl.typ.contains("Video"); }
                            });
                            ui.add_space(6.0);
                        }
                        if ui.button("Call History Clear Karo").clicked() { self.calls.clear(); }
                    },
                    Tab::Settings => {
                        ui.label(egui::RichText::new("Settings").strong().size(22.0).color(txt));
                        ui.add_space(8.0);
                        ui.label("Naam:"); ui.add(egui::TextEdit::singleline(&mut self.my_name).desired_width(260.0));
                        ui.label("Number:"); ui.add(egui::TextEdit::singleline(&mut self.my_number).desired_width(260.0));
                        ui.label("About:"); ui.add(egui::TextEdit::singleline(&mut self.my_about).desired_width(260.0));
                        ui.add_space(10.0);
                        ui.label("AI ko Naam Do:"); ui.add(egui::TextEdit::singleline(&mut self.ai_name).desired_width(260.0));
                        ui.label(format!("AI ka naam: {}", self.ai_name));
                        ui.label("Gemini API Key (Baad me kaam aayegi - Abhi jagah rakhi hai):"); ui.add(egui::TextEdit::singleline(&mut self.api_key).hint_text("AIza...").desired_width(260.0));
                        ui.checkbox(&mut self.test_mode, "TESTING MODE ON");
                        if self.test_mode && ui.button("Test AI Users Add Karo").clicked() { self.add_test_users(); }
                        ui.add_space(10.0);
                        ui.label("Last Seen:"); ui.add(egui::TextEdit::singleline(&mut self.privacy_last_seen).desired_width(260.0));
                        ui.label("Wallpaper:"); ui.add(egui::TextEdit::singleline(&mut self.wallpaper).desired_width(260.0));
                        ui.label(format!("Storage: {}", self.storage_used));
                        ui.label(format!("Invite: {}", self.invite_link));
                        ui.checkbox(&mut self.notif_on, "Notifications ON");
                        ui.checkbox(&mut self.dark_mode, "Dark Mode");
                        ui.add_space(10.0);
                        if ui.button("Logout").clicked() { self.logged = false; }
                    },
                }
            });
        });
    }
}

// --- FIXED PART ---
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    let mut options = eframe::NativeOptions::default();
    options.viewport = egui::ViewportBuilder::default().with_inner_size([420.0, 780.0]);
    options.android_app = Some(app);
    let _ = eframe::run_native(
        "AT World Matter",
        options,
        Box::new(|_| Ok(Box::new(MyApp::default()))),
    );
}

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 780.0]), ..Default::default() };
    eframe::run_native("AT World Matter", options, Box::new(|_| Ok(Box::new(MyApp::default()))))
}
