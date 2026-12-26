//! Windows registry read helpers for Dr Web Katana.

pub const APP_KEY: &str = "Software\\Dr\\Dr Web Katana";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dr Web Katana";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dr Web Katana") },
        RegValue { name: "Version",     value: String::from("v3.4.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dr Web Katana") },
        RegValue { name: "Publisher",       value: String::from("Dr") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dr Web Katana\\uninstall.exe\"") },
    ]
}
