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
                let chats = vec!["AT BRAIN", "Poster Wala", "Guard Check", "Festival Wala", "AT Family - GROUP"];
                for name in chats {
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
                ui.label("Festival Wala ka Status: Happy Festival!");
                if ui.button("Festival Wala ka Status Dekho").clicked() { self.selected_chat = "Festival Wala".to_string(); }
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
                if ui.button("Is Number pe Call Karo").clicked() && !self.call_number.is_empty() { self.call_msg = format!("{} ko Call lag rahi hai...", self.call_number); ctx.open_url(egui::OpenUrl { url: format!("tel:{}", self.call_number), new_tab: false }); }
                if !self.call_msg.is_empty() { ui.label(&self.call_msg); }
                ui.label("Call History");
                let calls = vec!["AT BRAIN - Aaj, Missed", "Poster Wala - Kal, Outgoing", "Festival Wala - Kal, Incoming", "Guard Check - Parso, Missed"];
                for c in calls { ui.label(c); }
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
                        self.call_msg = format!("{} Add Ho Gaya! Ab Chat / Call Kar Sakte Ho.", self.new_contact_name);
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
                if !call_num.is_empty() { self.call_msg = format!("{} ({}) ko Call lag rahi hai...", call_name, call_num); ctx.open_url(egui::OpenUrl { url: format!("tel:{}", call_num), new_tab: false }); }
                if let Some(i) = del_idx { if i < self.contacts.len() { let n = self.contacts[i].name.clone(); self.contacts.remove(i); self.call_msg = format!("{} Delete Ho Gaya!", n); } }
            }
        });
    }
}
#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_cc| {
        Ok(Box::new(MyApp::default()) as Box<dyn eframe::App>)
    }));
}
#[cfg(not(target_os = "android"))]
fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_cc| {
        Ok(Box::new(MyApp::default()) as Box<dyn eframe::App>)
    }));
}
