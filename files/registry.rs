//! Windows registry read helpers for Qiagen Clc Genomics Workbench.

pub const APP_KEY: &str = "Software\\Qiagen\\Qiagen Clc Genomics Workbench";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Qiagen Clc Genomics Workbench";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Qiagen Clc Genomics Workbench") },
        RegValue { name: "Version",     value: String::from("v2.1.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Qiagen Clc Genomics Workbench") },
        RegValue { name: "Publisher",       value: String::from("Qiagen") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Qiagen Clc Genomics Workbench\\uninstall.exe\"") },
    ]
}
