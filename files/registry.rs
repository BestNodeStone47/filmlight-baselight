//! Windows registry read helpers for Filmlight Baselight.

pub const APP_KEY: &str = "Software\\Filmlight\\Filmlight Baselight";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Filmlight Baselight";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Filmlight Baselight") },
        RegValue { name: "Version",     value: String::from("v1.9.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Filmlight Baselight") },
        RegValue { name: "Publisher",       value: String::from("Filmlight") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Filmlight Baselight\\uninstall.exe\"") },
    ]
}
