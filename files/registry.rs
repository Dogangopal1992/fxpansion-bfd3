//! Windows registry read helpers for Fxpansion Bfd3.

pub const APP_KEY: &str = "Software\\Fxpansion\\Fxpansion Bfd3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fxpansion Bfd3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fxpansion Bfd3") },
        RegValue { name: "Version",     value: String::from("v3.7.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fxpansion Bfd3") },
        RegValue { name: "Publisher",       value: String::from("Fxpansion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fxpansion Bfd3\\uninstall.exe\"") },
    ]
}
