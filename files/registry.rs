//! Windows registry read helpers for Exponential Audio Symphony 3D.

pub const APP_KEY: &str = "Software\\Exponential\\Exponential Audio Symphony 3D";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Exponential Audio Symphony 3D";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Exponential Audio Symphony 3D") },
        RegValue { name: "Version",     value: String::from("v2.7.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Exponential Audio Symphony 3D") },
        RegValue { name: "Publisher",       value: String::from("Exponential") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Exponential Audio Symphony 3D\\uninstall.exe\"") },
    ]
}
