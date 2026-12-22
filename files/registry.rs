//! Windows registry read helpers for Tone2 Warmverb.

pub const APP_KEY: &str = "Software\\Tone2\\Tone2 Warmverb";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tone2 Warmverb";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tone2 Warmverb") },
        RegValue { name: "Version",     value: String::from("v1.4.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tone2 Warmverb") },
        RegValue { name: "Publisher",       value: String::from("Tone2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tone2 Warmverb\\uninstall.exe\"") },
    ]
}
