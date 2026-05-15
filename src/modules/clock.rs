use chrono::Local;

pub fn now() -> String {
    let now = Local::now();
    now.format("%D  %H:%M").to_string()
}
