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
async fn install_binary_update(app: tauri::AppHandle, url: String, sha256: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/DYSAIT/driver-linux-m721pro-redragon/releases/download/") {
        return Err("url de atualização inválida".into());
    }
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("sha256 inválido".into());
    }
    let res = blocking(move || install_binary_update_blocking(&url, &sha256)).await?;
    if res.is_ok() {
        app.restart();
    }
    res
}

fn install_binary_update_blocking(url: &str, sha256: &str) -> Result<(), String> {
    use std::process::Command;
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    if current.components().any(|c| c.as_os_str() == "target") {
        return Err("atualização automática indisponível para build de desenvolvimento".into());
    }
    let mut rnd = [0u8; 8];
    std::io::Read::read_exact(
        &mut std::fs::File::open("/dev/urandom").map_err(|e| e.to_string())?,
        &mut rnd,
    )
    .map_err(|e| e.to_string())?;
    let suffix: String = rnd.iter().map(|b| format!("{b:02x}")).collect();
    let dir = std::env::temp_dir().join(format!("m721pro-update-{}-{suffix}", std::process::id()));
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&dir)
            .map_err(|e| format!("criar pasta temporaria: {e}"))?;
    }
    let tar = dir.join("update.tar.gz");
    let out = Command::new("curl")
        .args(["-fsSL", "--retry", "2", "-o"])
        .arg(&tar)
        .arg(url)
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() {
        return Err(format!("download falhou: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let out = Command::new("sha256sum").arg(&tar).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("sha256sum falhou".into());
    }
    let got = String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if got != sha256.to_ascii_lowercase() {
        return Err("checksum sha256 do download não confere".into());
    }
    let out = Command::new("tar")
        .arg("-xzf")
        .arg(&tar)
        .arg("-C")
        .arg(&dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("falha ao extrair o pacote".into());
    }
    let bin = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path().join("m721pro"))
        .find(|p| p.is_file())
        .ok_or("binário m721pro não encontrado no pacote")?;
    let new_path = current.with_file_name(format!(
        ".{}.new",
        current.file_name().and_then(|n| n.to_str()).unwrap_or("m721pro")
    ));
    std::fs::copy(&bin, &new_path)
        .map_err(|e| format!("sem permissão para atualizar {}: {e}", current.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&new_path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    std::fs::rename(&new_path, &current).map_err(|e| format!("falha ao substituir o binário: {e}"))?;
    if let (Some(icon), Ok(home)) = (bin.parent().map(|d| d.join("m721pro.png")).filter(|p| p.is_file()), std::env::var("HOME")) {
        let dst = std::path::PathBuf::from(home).join(".local/share/icons/hicolor/128x128/apps/m721pro.png");
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::copy(&icon, &dst);
    }
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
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
            install_binary_update,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar tauri");
}
