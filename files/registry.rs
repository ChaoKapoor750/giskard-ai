//! Windows registry read helpers for Giskard Ai.

pub const APP_KEY: &str = "Software\\Giskard\\Giskard Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Giskard Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Giskard Ai") },
        RegValue { name: "Version",     value: String::from("v2.3.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Giskard Ai") },
        RegValue { name: "Publisher",       value: String::from("Giskard") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Giskard Ai\\uninstall.exe\"") },
    ]
}
