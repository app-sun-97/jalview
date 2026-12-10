//! Windows registry read helpers for Jalview.

pub const APP_KEY: &str = "Software\\Jalview\\Jalview";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Jalview";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Jalview") },
        RegValue { name: "Version",     value: String::from("v3.1.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Jalview") },
        RegValue { name: "Publisher",       value: String::from("Jalview") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Jalview\\uninstall.exe\"") },
    ]
}
