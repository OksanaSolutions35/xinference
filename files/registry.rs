//! Windows registry read helpers for Xinference.

pub const APP_KEY: &str = "Software\\Xinference\\Xinference";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xinference";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xinference") },
        RegValue { name: "Version",     value: String::from("v3.7.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xinference") },
        RegValue { name: "Publisher",       value: String::from("Xinference") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xinference\\uninstall.exe\"") },
    ]
}
