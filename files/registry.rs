//! Windows registry read helpers for Pro Writing Aid Premium.

pub const APP_KEY: &str = "Software\\Pro\\Pro Writing Aid Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pro Writing Aid Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pro Writing Aid Premium") },
        RegValue { name: "Version",     value: String::from("v3.6.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pro Writing Aid Premium") },
        RegValue { name: "Publisher",       value: String::from("Pro") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pro Writing Aid Premium\\uninstall.exe\"") },
    ]
}
