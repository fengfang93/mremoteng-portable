//! Windows registry read helpers for Mremoteng Portable.

pub const APP_KEY: &str = "Software\\Mremoteng\\Mremoteng Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mremoteng Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mremoteng Portable") },
        RegValue { name: "Version",     value: String::from("v2.6.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mremoteng Portable") },
        RegValue { name: "Publisher",       value: String::from("Mremoteng") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mremoteng Portable\\uninstall.exe\"") },
    ]
}
