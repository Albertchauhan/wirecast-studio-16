//! Windows registry read helpers for Wirecast Studio 16.

pub const APP_KEY: &str = "Software\\Wirecast\\Wirecast Studio 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wirecast Studio 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wirecast Studio 16") },
        RegValue { name: "Version",     value: String::from("v4.7.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wirecast Studio 16") },
        RegValue { name: "Publisher",       value: String::from("Wirecast") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wirecast Studio 16\\uninstall.exe\"") },
    ]
}
