#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
mod dpi_table;
mod protocol;

use device::HidrawDev;
use protocol::{ControlInfo, DeviceState, ProfileSettings};

/// Roda I/O bloqueante (hidraw/sysfs com sleeps) fora da thread da UI.
async fn blocking<T, F>(f: F) -> Result<T, String>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn discover() -> Vec<HidrawDev> {
    blocking(device::discover).await.unwrap_or_default()
}

#[tauri::command]
fn control_info() -> ControlInfo {
    protocol::control_info()
}

#[tauri::command]
async fn read_state() -> Result<DeviceState, String> {
    blocking(protocol::read_state).await?
}

#[tauri::command]
async fn apply_profile(profile: u8, settings: ProfileSettings) -> Result<DeviceState, String> {
    blocking(move || {
        protocol::apply_profile(profile, &settings)?;
        protocol::read_state()
    })
    .await?
}

#[tauri::command]
async fn activate_profile(profile: u8) -> Result<DeviceState, String> {
    blocking(move || {
        protocol::activate_profile(profile)?;
        protocol::read_state()
    })
    .await?
}

#[tauri::command]
async fn list_profiles() -> Vec<String> {
    blocking(protocol::list_profiles).await.unwrap_or_default()
}

#[tauri::command]
async fn save_profile(name: String, settings: ProfileSettings) -> Result<Vec<String>, String> {
    blocking(move || protocol::save_profile(&name, &settings)).await?
}

#[tauri::command]
async fn load_profile(name: String) -> Result<ProfileSettings, String> {
    blocking(move || protocol::load_profile(&name)).await?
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
