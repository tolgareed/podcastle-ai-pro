//! Windows registry read helpers for Podcastle Ai Pro.

pub const APP_KEY: &str = "Software\\Podcastle\\Podcastle Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Podcastle Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Podcastle Ai Pro") },
        RegValue { name: "Version",     value: String::from("v2.8.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Podcastle Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Podcastle") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Podcastle Ai Pro\\uninstall.exe\"") },
    ]
}
