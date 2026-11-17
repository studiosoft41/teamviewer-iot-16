//! Windows registry read helpers for Teamviewer Iot 16.

pub const APP_KEY: &str = "Software\\Teamviewer\\Teamviewer Iot 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Teamviewer Iot 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Teamviewer Iot 16") },
        RegValue { name: "Version",     value: String::from("v4.3.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Teamviewer Iot 16") },
        RegValue { name: "Publisher",       value: String::from("Teamviewer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Teamviewer Iot 16\\uninstall.exe\"") },
    ]
}
