use eframe::{ App, egui::{ self, ahash::HashMap } };
use serde::{ Serialize, Deserialize };
use std::{ fs, hash::Hash };
use time::Date;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Simple Login Man",
        options,
        Box::new(|cc| Ok(Box::new(MyApp::new(cc))))
    )
}
impl Default for Date {
    fn default() -> Self {
        use time::OffsetDateTime;

        OffsetDateTime::now_utc().date()
    }
}

#[derive(serde::Serialize, serde::Deserialize, Hash, Eq, PartialEq, Debug, Clone)]
struct Password {
    hash: String,
    salt: String,
    date_set: Date,
}
#[derive(serde::Serialize, serde::Deserialize, Hash, Eq, PartialEq, Debug, Clone)]
struct User {
    username: String,
    display_name: String,
    password_hash: Password,
    times_logged_in: i32,
    attempted_logins: i32,
    correct_logins: i32,
    date_registered: Date,
    date_last_login: Date,
    date_until_user_expiry: Date,
    last_5_password_hashes: [Password; 5],
    last_5_login_dates: [Date; 5],
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Data {
    user_count: u32,
    users: HashMap<u32, User>,
}

struct MyApp {
    // counter: i32,
    text: String,
    data: Data,
}

impl Default for Password {
    fn default() -> Self {
        Self {
            hash: String::new(),
            salt: String::new(),
            date_set: Date::default(),
        }
    }
}

impl Default for User {
    fn default() -> Self {
        Self {
            username: String::new(),
            display_name: String::new(),
            password_hash: Password::default(),
            times_logged_in: 0,
            attempted_logins: 0,
            correct_logins: 0,
            date_registered: Date::default(),
            date_last_login: Date::default(),
            date_until_user_expiry: Date::default(),
            last_5_password_hashes: std::array::from_fn(|_| Password::default()),
            last_5_login_dates: std::array::from_fn(|_| Date::default()),
        }
    }
}

impl Default for Data {
    fn default() -> Self {
        Self {
            user_count: 0,
            users: HashMap::new(),
        }
    }
}

impl MyApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let data = match fs::read_to_string("data.json") {
            Ok(content) =>
                serde_json
                    ::from_str(&content)
                    .unwrap_or_else(|_| panic!("Failed to parse data.json: {content}")),
            Err(err) => {
                dbg!(err);
                Data::default()
            }
        };
        Self {
            text: String::new(),
            data: data,
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.vertical_centered(|ui| {
            ui.heading("Simple Login Man");

            ui.add_space(10.0);

            if ui.button("Increment").clicked() {
                self.counter += 1;
            }

            ui.label(format!("Counter: {}", self.counter));

            ui.add_space(10.0);

            ui.text_edit_singleline(&mut self.text);

            if !self.text.is_empty() {
                ui.label(format!("You typed: {}", self.text));
            }
        });
    }
}
