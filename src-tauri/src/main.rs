#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
mod dpi_table;
mod protocol;

use device::HidrawDev;
use protocol::{ControlInfo, DeviceState, ProfileSettings};

#[tauri::command]
fn discover() -> Vec<HidrawDev> {
    device::discover()
}

#[tauri::command]
fn control_info() -> ControlInfo {
    protocol::control_info()
}

#[tauri::command]
fn read_state() -> Result<DeviceState, String> {
    protocol::read_state()
}

#[tauri::command]
fn apply_profile(profile: u8, settings: ProfileSettings) -> Result<DeviceState, String> {
    protocol::apply_profile(profile, &settings)?;
    protocol::read_state()
}

#[tauri::command]
fn activate_profile(profile: u8) -> Result<DeviceState, String> {
    protocol::activate_profile(profile)?;
    protocol::read_state()
}

#[tauri::command]
fn list_profiles() -> Vec<String> {
    protocol::list_profiles()
}

#[tauri::command]
fn save_profile(name: String, settings: ProfileSettings) -> Result<Vec<String>, String> {
    protocol::save_profile(&name, &settings)
}

#[tauri::command]
fn load_profile(name: String) -> Result<ProfileSettings, String> {
    protocol::load_profile(&name)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            discover,
            control_info,
            read_state,
            apply_profile,
            activate_profile,
            list_profiles,
            save_profile,
            load_profile
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar tauri");
}
