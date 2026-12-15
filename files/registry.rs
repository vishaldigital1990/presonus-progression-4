//! Windows registry read helpers for Presonus Progression 4.

pub const APP_KEY: &str = "Software\\Presonus\\Presonus Progression 4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Presonus Progression 4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Presonus Progression 4") },
        RegValue { name: "Version",     value: String::from("v1.8.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Presonus Progression 4") },
        RegValue { name: "Publisher",       value: String::from("Presonus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Presonus Progression 4\\uninstall.exe\"") },
    ]
}
