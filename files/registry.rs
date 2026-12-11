//! Windows registry read helpers for Softube Bass Amp Room.

pub const APP_KEY: &str = "Software\\Softube\\Softube Bass Amp Room";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Bass Amp Room";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Bass Amp Room") },
        RegValue { name: "Version",     value: String::from("v3.4.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Bass Amp Room") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Bass Amp Room\\uninstall.exe\"") },
    ]
}
