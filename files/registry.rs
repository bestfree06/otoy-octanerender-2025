//! Windows registry read helpers for Otoy Octanerender 2025.

pub const APP_KEY: &str = "Software\\Otoy\\Otoy Octanerender 2025";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Otoy Octanerender 2025";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Otoy Octanerender 2025") },
        RegValue { name: "Version",     value: String::from("v4.5.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Otoy Octanerender 2025") },
        RegValue { name: "Publisher",       value: String::from("Otoy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Otoy Octanerender 2025\\uninstall.exe\"") },
    ]
}
