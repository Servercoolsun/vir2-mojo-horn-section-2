//! Windows registry read helpers for Vir2 Mojo Horn Section 2.

pub const APP_KEY: &str = "Software\\Vir2\\Vir2 Mojo Horn Section 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vir2 Mojo Horn Section 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vir2 Mojo Horn Section 2") },
        RegValue { name: "Version",     value: String::from("v3.1.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vir2 Mojo Horn Section 2") },
        RegValue { name: "Publisher",       value: String::from("Vir2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vir2 Mojo Horn Section 2\\uninstall.exe\"") },
    ]
}
