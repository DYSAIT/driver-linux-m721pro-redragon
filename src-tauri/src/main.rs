#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
mod dpi_table;
mod protocol;

use device::HidrawDev;
use protocol::{ActiveState, ControlInfo, DeviceState, Led, LedMode, ProfileSettings};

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
fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
async fn read_state() -> Result<DeviceState, String> {
    blocking(protocol::read_state).await?
}

#[tauri::command]
async fn read_active() -> Result<ActiveState, String> {
    blocking(protocol::read_active).await?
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

#[tauri::command]
async fn apply_stage_color() -> Result<DeviceState, String> {
    blocking(protocol::apply_stage_color).await?
}

#[tauri::command]
async fn set_stage_color(stage: u8, color: [u8; 3]) -> Result<Vec<[u8; 3]>, String> {
    blocking(move || protocol::save_stage_color(stage, color)).await?
}

#[tauri::command]
async fn list_led_modes() -> Vec<LedMode> {
    blocking(protocol::list_led_modes).await.unwrap_or_default()
}

#[tauri::command]
async fn save_led_mode(name: String, led: Led) -> Result<Vec<LedMode>, String> {
    blocking(move || protocol::save_led_mode(&name, &led)).await?
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("url inválida".into());
    }
    std::process::Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    // GTK3 tenta o KWin via org.kde.kwin.ColorPicker (nome inexistente no Plasma 6),
    // quebrando o conta-gotas do seletor de cor. O portal expõe Screenshot.PickColor.
    if std::env::var_os("GTK_USE_PORTAL").is_none() {
        // ponytail: set_var before GTK/threads init; ok here because main runs single-threaded.
        unsafe { std::env::set_var("GTK_USE_PORTAL", "1") };
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            discover,
            control_info,
            app_version,
            read_state,
            read_active,
            apply_profile,
            activate_profile,
            list_profiles,
            save_profile,
            load_profile,
            apply_stage_color,
            set_stage_color,
            list_led_modes,
            save_led_mode,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar tauri");
}
