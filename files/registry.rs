//! Windows registry read helpers for Stacher 7 Ytdlp Gui.

pub const APP_KEY: &str = "Software\\Stacher\\Stacher 7 Ytdlp Gui";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stacher 7 Ytdlp Gui";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stacher 7 Ytdlp Gui") },
        RegValue { name: "Version",     value: String::from("v4.5.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stacher 7 Ytdlp Gui") },
        RegValue { name: "Publisher",       value: String::from("Stacher") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stacher 7 Ytdlp Gui\\uninstall.exe\"") },
    ]
}
