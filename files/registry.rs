//! Windows registry read helpers for Izotope Neutron 3 Advanced.

pub const APP_KEY: &str = "Software\\Izotope\\Izotope Neutron 3 Advanced";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Izotope Neutron 3 Advanced";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Izotope Neutron 3 Advanced") },
        RegValue { name: "Version",     value: String::from("v3.3.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Izotope Neutron 3 Advanced") },
        RegValue { name: "Publisher",       value: String::from("Izotope") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Izotope Neutron 3 Advanced\\uninstall.exe\"") },
    ]
}
