use std::fs;

pub fn save(data: &str) {
    fs::write("passwords.json", data).unwrap();
}

pub fn load() -> Option<String> {
    fs::read_to_string("passwords.json").ok()
}
