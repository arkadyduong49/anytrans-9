//! Windows registry read helpers for Anytrans 9.

pub const APP_KEY: &str = "Software\\Anytrans\\Anytrans 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Anytrans 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Anytrans 9") },
        RegValue { name: "Version",     value: String::from("v1.3.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Anytrans 9") },
        RegValue { name: "Publisher",       value: String::from("Anytrans") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Anytrans 9\\uninstall.exe\"") },
    ]
}
