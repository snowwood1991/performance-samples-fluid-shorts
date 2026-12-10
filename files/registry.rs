//! Windows registry read helpers for Performance Samples Fluid Shorts.

pub const APP_KEY: &str = "Software\\Performance\\Performance Samples Fluid Shorts";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Performance Samples Fluid Shorts";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Performance Samples Fluid Shorts") },
        RegValue { name: "Version",     value: String::from("v4.6.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Performance Samples Fluid Shorts") },
        RegValue { name: "Publisher",       value: String::from("Performance") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Performance Samples Fluid Shorts\\uninstall.exe\"") },
    ]
}
