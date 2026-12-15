//! Windows registry read helpers for Reason Studios Mimic.

pub const APP_KEY: &str = "Software\\Reason\\Reason Studios Mimic";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Reason Studios Mimic";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Reason Studios Mimic") },
        RegValue { name: "Version",     value: String::from("v2.8.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Reason Studios Mimic") },
        RegValue { name: "Publisher",       value: String::from("Reason") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Reason Studios Mimic\\uninstall.exe\"") },
    ]
}
