//! Windows registry read helpers for Waves L2 Ultramaximizer.

pub const APP_KEY: &str = "Software\\Waves\\Waves L2 Ultramaximizer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves L2 Ultramaximizer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves L2 Ultramaximizer") },
        RegValue { name: "Version",     value: String::from("v1.1.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves L2 Ultramaximizer") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves L2 Ultramaximizer\\uninstall.exe\"") },
    ]
}
