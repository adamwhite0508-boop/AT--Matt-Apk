use eframe::egui;
use std::sync::OnceLock;

#[derive(Clone, PartialEq)]
enum Tab { Chats, Updates, Ads, Calls, Contacts }

#[derive(Clone)]
struct Msg { name: String, text: String }

#[derive(Default)]
struct MyApp {
    my_name: String,
    input: String,
    messages: Vec<Msg>,
    name_done: bool,
    selected_chat: String,
    tab: Tab,
}

impl Default for Tab { fn default() -> Self { Tab::Chats } }

// Phone ka Contact List kholne ke liye
static ANDROID_APP: OnceLock<winit::platform::android::activity::AndroidApp> = OnceLock::new();

fn open_phone_contacts() {
    #[cfg(target_os = "android")]
    {
        if let Some(app) = ANDROID_APP.get() {
            // Android ka system Contact Picker kholo
            // ACTION_PICK -> ContactsContract.Contacts.CONTENT_URI
            let vm = unsafe { jni::JavaVM::from_raw(app.vm_ptr() as *mut _) }.unwrap();
            let mut env = vm.attach_current_thread().unwrap();
            let activity = unsafe { jni::objects::JObject::from_raw(app.activity_as_ptr() as *mut _) };
            
            let intent_class = env.find_class("android/content/Intent").unwrap();
            let intent = env.new_object(intent_class, "(Ljava/lang/String;Landroid/net/Uri;)V", &[
                jni::objects::JValue::Object(&env.new_string("android.intent.action.PICK").unwrap().into()),
                jni::objects::JValue::Object(&env.call_static_method("android/provider/ContactsContract$Contacts", "getContentUri", "()Landroid/net/Uri;", &[]).unwrap().l().unwrap()),
            ]).unwrap();
            
            let _ = env.call_method(activity, "startActivity", "(Landroid/content/Intent;)V", &[jni::objects::JValue::Object(&intent)]);
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        // Computer me test karne pe kuch nahi hoga
    }
}

impl MyApp {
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
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(28.0);
            ui.label(egui::RichText::new("  AT World Matter").size(22.0).strong().color(egui::Color32::WHITE));
            ui.add_space(8.0);
        });

        if self.name_done && !self.selected_chat.is_empty() {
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

        if self.name_done && self.selected_chat.is_empty() {
            egui::TopBottomPanel::bottom("bottom_nav").show(ctx, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 10.0) / 5.0;
                    if ui.add_sized([w, 42.0], egui::Button::new("💬\nChats")).clicked() { self.tab = Tab::Chats; }
                    if ui.add_sized([w, 42.0], egui::Button::new("🔄\nUpdates")).clicked() { self.tab = Tab::Updates; }
                    if ui.add_sized([w, 42.0], egui::Button::new("📢\nAds")).clicked() { self.tab = Tab::Ads; }
                    if ui.add_sized([w, 42.0], egui::Button::new("📞\nCalls")).clicked() { self.tab = Tab::Calls; }
                    if ui.add_sized([w, 42.0], egui::Button::new("👤\nContacts")).clicked() { self.tab = Tab::Contacts; }
                });
                ui.add_space(18.0);
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if !self.name_done {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("AT World Matter me Swagat Hai").size(20.0).strong());
                    ui.add_space(10.0);
                    ui.label("Apna Naam Likho:");
                });
                ui.add_space(8.0);
                ui.text_edit_singleline(&mut self.my_name);
                ui.add_space(12.0);
                if ui.button("Chat Shuru Karo").clicked() {
                    if !self.my_name.trim().is_empty() {
                        self.name_done = true;
                        self.messages.push(Msg { name: "AT BRAIN".to_string(), text: format!("Namaste {}! Mai AT BRAIN hu.", self.my_name) });
                    }
                }
                return;
            }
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
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Chats").size(18.0).strong());
                    ui.separator();
                    for (name, last) in vec![("AT BRAIN","Haan Malik! Ka haal ba?"),("Poster Wala","Poster Ready Hai")] {
                        if ui.button(format!("{} \n{}", name, last)).clicked() { self.selected_chat = name.to_string(); }
                        ui.separator();
                    }
                },
                Tab::Updates => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Updates").size(18.0).strong());
                    ui.separator();
                    ui.label("📸 AT BRAIN ka Status: Naya Poster Aa Gaya!");
                },
                Tab::Ads => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Ads").size(18.0).strong());
                    ui.separator();
                    ui.label("📢 AD: AT World Matter - Best Poster Yahi Milega!");
                },
                Tab::Calls => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Calls").size(18.0).strong());
                    ui.separator();
                    ui.label("📞 AT BRAIN - Aaj, Missed Call");
                },
                Tab::Contacts => {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Contacts").size(18.0).strong());
                    ui.separator();
                    ui.label("Phone ke contacts se select karo, jaise WhatsApp me hota hai.");
                    ui.add_space(15.0);
                    // YE BUTTON DABATE HI PHONE KA CONTACT LIST KHULEGA
                    if ui.button("📱 Phone Contacts Kholo").clicked() {
                        open_phone_contacts();
                    }
                    ui.add_space(10.0);
                    ui.label("Yahan se kisi ka bhi number select karo, wo chat me aa jayega.");
                    ui.add_space(10.0);
                    // Jaldi ke liye purane chats
                    if ui.button("AT BRAIN se Chat Karo").clicked() { self.selected_chat = "AT BRAIN".to_string(); }
                },
            }
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let _ = ANDROID_APP.set(app.clone());
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_| Ok(Box::new(MyApp::default()))));
}
#[cfg(not(target_os = "android"))]
fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native("AT World Matter", options, Box::new(|_| Ok(Box::new(MyApp::default()))));
}
