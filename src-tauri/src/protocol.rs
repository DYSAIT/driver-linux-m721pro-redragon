//! Protocolo Holtek 04d9:fc5c (Redragon M721-Pro): DPI, polling rate e LEDs.
//! Baseado em sekhnat/redragon-mouse-linux (models/holtek-04d9-fc5c.toml,
//! docs/hardware-checkpoint.md).

use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread::sleep;
use std::time::Duration;

use crate::device::{HINT_UDEV, discover};
use crate::dpi_table::{DPI_CODES, code_for_dpi, dpi_for_code};

const CMD_BEGIN: u8 = 0xF5;
const CMD_WRITE: u8 = 0xF3;
const CMD_READ: u8 = 0xF2;
const CMD_COMMIT: u8 = 0xF1;
const PAYLOAD_OFFSET: usize = 8;
const FRAME_DELAY: Duration = Duration::from_millis(10);

// Sessoes F5 no mesmo hidraw nao podem se sobrepor (sync da UI x Aplicar).
static DEV_LOCK: Mutex<()> = Mutex::new(());

fn lock_device() -> std::sync::MutexGuard<'static, ()> {
    DEV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

const PROFILE_PAGES: [u16; 5] = [0x0042, 0x0102, 0x01b2, 0x0262, 0x0312];

/// Cor indicadora padrao de cada estagio de DPI (o firmware pisca essa cor ao
/// trocar de estagio e volta para a cor do perfil; o app regrava a cor do
/// estagio). O estagio 1 e personalizavel pelo usuario (stage_colors.json).
pub const STAGE_COLORS: [[u8; 3]; 5] = [
    [255, 0, 0],
    [0, 0, 255],
    [0, 255, 0],
    [255, 0, 255],
    [255, 255, 0],
];

fn stage_colors_path() -> Result<PathBuf, String> {
    Ok(config_base()?.join("stage_colors.json"))
}

pub fn stage_colors_saved() -> bool {
    stage_colors_path()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|d| serde_json::from_str::<Vec<[u8; 3]>>(&d).ok())
        .is_some()
}

fn merge_stage_colors(saved: Option<Vec<[u8; 3]>>) -> [[u8; 3]; 5] {
    let mut out = STAGE_COLORS;
    // so o estagio 1 e personalizavel; 2-5 sempre usam os padroes
    if let Some(c) = saved.and_then(|v| v.into_iter().next()) {
        out[0] = c;
    }
    out
}

pub fn stage_colors() -> [[u8; 3]; 5] {
    let saved = stage_colors_path()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|d| serde_json::from_str::<Vec<[u8; 3]>>(&d).ok());
    merge_stage_colors(saved)
}

pub fn save_stage_color(stage: u8, color: [u8; 3]) -> Result<Vec<[u8; 3]>, String> {
    if stage >= 5 {
        return Err(format!("estagio invalido: {}", stage + 1));
    }
    if stage != 0 {
        return Err(format!("estagio {} usa cor padrao", stage + 1));
    }
    let mut colors = stage_colors();
    colors[stage as usize] = color;
    let path = stage_colors_path()?;
    let json = serde_json::to_string_pretty(&colors.to_vec()).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &json).map_err(|e| format!("salvar cor do estagio: {e}"))?;
    std::fs::rename(&tmp, &path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("salvar cor do estagio: {e}")
    })?;
    Ok(colors.to_vec())
}
const COMMIT_FLAGS: [u8; 5] = [0x04, 0x01, 0x02, 0x08, 0x10];

pub const MODES: &[(&str, &str, u16, bool, bool)] = &[
    // (id, label, code=(mode<<8)|mode2, uses_color, uses_speed)
    ("breathing", "Breathing", 0x0104, true, true),
    ("rainbow", "Rainbow", 0x0108, false, true),
    ("steady", "Full lighted", 0x0102, true, false),
    ("wave", "Wave", 0x0200, false, true),
    ("trace", "Go without trace", 0x0600, true, true),
    ("reactive", "Reactive", 0x0700, true, true),
    ("flash", "Flash", 0x0110, true, true),
    ("off", "Off", 0x0000, false, false),
];

#[derive(Clone, Debug, Serialize)]
pub struct ModeInfo {
    pub id: String,
    pub label: String,
    pub uses_color: bool,
    pub uses_speed: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct ControlInfo {
    pub modes: Vec<ModeInfo>,
    pub dpi_values: Vec<u16>,
    pub polling_rates: Vec<u16>,
    pub profiles: usize,
    pub stage_colors: Vec<[u8; 3]>,
    pub stage_colors_saved: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Led {
    pub mode: String,
    pub color: [u8; 3],
    /// Nivel de velocidade 0..=8 (0 = sem velocidade).
    pub speed: u8,
    pub brightness: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw: Option<[u8; 2]>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DpiStage {
    pub enabled: bool,
    pub dpi: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw: Option<u16>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProfileSettings {
    pub dpi_stages: Vec<DpiStage>,
    pub active_stage: u8,
    pub polling_hz: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polling_raw: Option<u8>,
    pub led: Led,
}

#[derive(Clone, Debug, Serialize)]
pub struct DeviceState {
    pub active_profile: u8,
    pub profiles: Vec<ProfileSettings>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ActiveState {
    pub active_profile: u8,
    pub active_stage: u8,
    pub led: Led,
}

pub fn control_info() -> ControlInfo {
    ControlInfo {
        modes: MODES
            .iter()
            .map(|(id, label, _, c, s)| ModeInfo {
                id: id.to_string(),
                label: label.to_string(),
                uses_color: *c,
                uses_speed: *s,
            })
            .collect(),
        dpi_values: DPI_CODES.iter().map(|(d, _)| *d).collect(),
        polling_rates: vec![125, 250, 500, 1000],
        profiles: 5,
        stage_colors: stage_colors().to_vec(),
        stage_colors_saved: stage_colors_saved(),
    }
}

fn poll_addr(profile: u8) -> u16 {
    match profile {
        0..=2 => 0x0032 + 2 * profile as u16,
        _ => 0x0038 + 2 * (profile as u16 - 3),
    }
}

fn poll_code(hz: u16) -> Option<u8> {
    match hz {
        1000 => Some(1),
        500 => Some(2),
        250 => Some(4),
        125 => Some(8),
        _ => None,
    }
}

fn poll_hz(code: u8) -> u16 {
    match code {
        1 => 1000,
        2 => 500,
        4 => 250,
        8 => 125,
        _ => 0,
    }
}

fn mode_by_id(id: &str) -> Option<(u8, u8, bool, bool)> {
    MODES
        .iter()
        .find(|(mid, ..)| *mid == id)
        .map(|(_, _, code, c, s)| ((code >> 8) as u8, (code & 0xff) as u8, *c, *s))
}

fn mode_id_by_code(mode: u8, mode2: u8) -> String {
    let code = ((mode as u16) << 8) | mode2 as u16;
    MODES
        .iter()
        .find(|(_, _, c, ..)| *c == code)
        .map(|(id, ..)| id.to_string())
        .unwrap_or_default()
}

fn vendor_path() -> Result<PathBuf, String> {
    discover()
        .into_iter()
        .find(|d| d.vendor_page)
        .map(|d| d.path)
        .ok_or_else(|| "Redragon M721-Pro nao encontrado".to_string())
}

struct Hid {
    fd: libc::c_int,
}

impl Drop for Hid {
    fn drop(&mut self) {
        unsafe { libc::close(self.fd) };
    }
}

impl Hid {
    fn open(path: &Path) -> Result<Self, String> {
        let cpath = std::ffi::CString::new(path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        let fd = unsafe { libc::open(cpath.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
        if fd < 0 {
            let e = io::Error::last_os_error();
            return Err(if e.kind() == io::ErrorKind::PermissionDenied {
                HINT_UDEV.to_string()
            } else {
                format!("open {}: {e}", path.display())
            });
        }
        Ok(Hid { fd })
    }

    fn ioctl(&self, bytes: &mut [u8], nr: u8) -> Result<i32, String> {
        let len = bytes.len();
        let req = (3u64 << 30 | (len as u64) << 16 | (b'H' as u64) << 8 | nr as u64) as libc::c_ulong;
        let rc = unsafe { libc::ioctl(self.fd, req, bytes.as_mut_ptr()) };
        if rc < 0 {
            return Err(format!("hidraw ioctl: {}", io::Error::last_os_error()));
        }
        Ok(rc)
    }
}

/// Tamanho total (com report ID) de cada feature report.
fn report_total(id: u8) -> Result<usize, String> {
    match id {
        2 => Ok(16),
        3 => Ok(64),
        4 => Ok(256),
        _ => Err(format!("report {id} nao suportado")),
    }
}

impl Hid {
    fn set_feature(&self, bytes: &[u8]) -> Result<(), String> {
        let mut buf = bytes.to_vec();
        self.ioctl(&mut buf, 0x06).map(|_| ())
    }

    fn get_feature(&self, id: u8, total: usize) -> Result<Vec<u8>, String> {
        let mut buf = vec![0u8; total];
        buf[0] = id;
        let rc = self.ioctl(&mut buf, 0x07)? as usize;
        buf.truncate(rc.min(total));
        Ok(buf)
    }

    fn send(&self, report_id: u8, cmd: u8, addr_or_arg: u16, len: u8, payload: &[u8]) -> Result<(), String> {
        let total = report_total(report_id)?;
        if PAYLOAD_OFFSET + payload.len() > total {
            return Err(format!("payload {len} nao cabe no report {report_id}"));
        }
        let mut frame = vec![0u8; total];
        frame[0] = report_id;
        frame[1] = cmd;
        frame[2..4].copy_from_slice(&addr_or_arg.to_le_bytes());
        frame[4] = len;
        frame[PAYLOAD_OFFSET..PAYLOAD_OFFSET + payload.len()].copy_from_slice(payload);
        self.set_feature(&frame)?;
        sleep(FRAME_DELAY);
        Ok(())
    }

    fn begin(&self, closing: bool) -> Result<(), String> {
        self.send(2, CMD_BEGIN, closing as u16, 0, &[])
    }

    fn write(&self, addr: u16, payload: &[u8]) -> Result<(), String> {
        let report_id = if payload.len() <= 8 { 2 } else { 3 };
        self.send(report_id, CMD_WRITE, addr, payload.len() as u8, payload)
    }

    fn read(&self, report_id: u8, addr: u16, len: usize) -> Result<Vec<u8>, String> {
        let total = report_total(report_id)?;
        let mut frame = vec![0u8; total];
        frame[0] = report_id;
        frame[1] = CMD_READ;
        frame[2..4].copy_from_slice(&addr.to_le_bytes());
        frame[4] = len as u8;
        self.set_feature(&frame)?;
        sleep(FRAME_DELAY);
        let resp = self.get_feature(report_id, total)?;
        let needed = PAYLOAD_OFFSET + len;
        if resp.len() < needed {
            return Err(format!("resposta curta: {} bytes (esperado {needed})", resp.len()));
        }
        Ok(resp[PAYLOAD_OFFSET..needed].to_vec())
    }

    fn commit(&self) -> Result<(), String> {
        for flag in COMMIT_FLAGS {
            self.set_feature(&{
                let mut f = vec![0u8; 16];
                f[0] = 2;
                f[1] = CMD_COMMIT;
                f[2] = 0x02;
                f[3] = flag;
                f
            })?;
            sleep(FRAME_DELAY);
        }
        Ok(())
    }

    /// Abre sessao F5 00, executa body e SEMPRE envia F5 01.
    fn session<R>(&self, body: impl FnOnce(&Hid) -> Result<R, String>) -> Result<R, String> {
        self.begin(false)?;
        let result = body(self);
        let closed = self.begin(true);
        let value = result?;
        closed?;
        Ok(value)
    }
}

fn parse_led(led_bytes: &[u8]) -> Led {
    let mode = mode_id_by_code(led_bytes[3], led_bytes[5]);
    let uses_speed = mode_by_id(&mode).map(|(_, _, _, s)| s).unwrap_or(true);
    let stored_speed = led_bytes[4];
    let speed = if uses_speed && stored_speed > 0 {
        9u8.saturating_sub(stored_speed)
    } else {
        0
    };
    let raw = mode.is_empty().then_some([led_bytes[3], led_bytes[5]]);
    Led {
        mode,
        color: [led_bytes[0], led_bytes[1], led_bytes[2]],
        speed,
        brightness: led_bytes[6],
        raw,
    }
}

pub fn read_state() -> Result<DeviceState, String> {
    let _guard = lock_device();
    read_state_locked()
}

/// Leitura leve do perfil/estagio/LED ativos para o polling da UI.
pub fn read_active() -> Result<ActiveState, String> {
    let _guard = lock_device();
    let path = vendor_path()?;
    let hid = Hid::open(&path)?;
    hid.session(|h| {
        let active = h.read(2, 0x002c, 2)?;
        let active_profile = active[0].min(4);
        let page = h.read(3, PROFILE_PAGES[active_profile as usize], 32)?;
        let active_stage = page[0].min(4);
        let led_bytes = h.read(2, 0x0449 + 8 * active_profile as u16, 7)?;
        Ok(ActiveState {
            active_profile,
            active_stage,
            led: parse_led(&led_bytes),
        })
    })
}

fn read_state_locked() -> Result<DeviceState, String> {
    let path = vendor_path()?;
    let hid = Hid::open(&path)?;
    hid.session(|h| {
        let active = h.read(2, 0x002c, 2)?;
        let active_profile = active[0].min(4);
        let mut profiles = Vec::with_capacity(5);
        for p in 0..5u8 {
            let page = h.read(3, PROFILE_PAGES[p as usize], 32)?;
            let active_stage = page[0].min(4);
            let mut dpi_stages = Vec::with_capacity(5);
            for s in 0..5usize {
                let off = 2 + 6 * s;
                let raw = u16::from_le_bytes([page[off + 1], page[off + 2]]);
                let dpi = dpi_for_code(raw);
                dpi_stages.push(DpiStage {
                    enabled: page[off] != 0,
                    dpi: dpi.unwrap_or(0),
                    raw: dpi.is_none().then_some(raw),
                });
            }
            let led_bytes = h.read(2, 0x0449 + 8 * p as u16, 7)?;
            let poll = h.read(2, poll_addr(p), 1)?;
            let hz = poll_hz(poll[0]);
            profiles.push(ProfileSettings {
                dpi_stages,
                active_stage,
                polling_hz: hz,
                polling_raw: (hz == 0).then_some(poll[0]),
                led: parse_led(&led_bytes),
            });
        }
        Ok(DeviceState { active_profile, profiles })
    })
}

/// Regrava no perfil ativo a cor do estagio de DPI ativo (o firmware pisca a
/// cor do estagio e depois restaura a cor antiga do perfil; o app mantem a
/// cor padrao de cada estagio; o estagio 1 e personalizavel).
pub fn apply_stage_color() -> Result<DeviceState, String> {
    let _guard = lock_device();
    let path = vendor_path()?;
    let hid = Hid::open(&path)?;
    hid.session(|h| {
        let active = h.read(2, 0x002c, 2)?;
        let p = active[0].min(4);
        let page = h.read(3, PROFILE_PAGES[p as usize], 32)?;
        let stage = page[0].min(4) as usize;
        let addr = 0x0449 + 8 * p as u16;
        let mut led = h.read(2, addr, 7)?;
        led[0..3].copy_from_slice(&stage_colors()[stage]);
        h.write(addr, &led)?;
        h.commit()?;
        Ok(())
    })?;
    read_state_locked()
}

/// Grava DPI, polling e LED de um perfil e aplica com a sequencia de commit.
fn validate_settings(s: &ProfileSettings) -> Result<(), String> {
    if s.dpi_stages.len() != 5 {
        return Err("esperados 5 estagios de DPI".into());
    }
    if !s.dpi_stages.iter().any(|st| st.enabled) {
        return Err("pelo menos um estagio de DPI deve estar ativo".into());
    }
    if !s.dpi_stages[s.active_stage.min(4) as usize].enabled {
        return Err("o estagio de DPI ativo esta desligado".into());
    }
    Ok(())
}

fn stage_code(st: &DpiStage) -> Result<u16, String> {
    code_for_dpi(st.dpi)
        .or(st.raw)
        .ok_or_else(|| format!("DPI sem suporte: {}", st.dpi))
}

fn poll_code_for(s: &ProfileSettings) -> Result<u8, String> {
    poll_code(s.polling_hz)
        .or(s.polling_raw)
        .ok_or_else(|| format!("polling invalido: {} Hz", s.polling_hz))
}

fn led_mode_for(led: &Led) -> Result<(u8, u8, bool), String> {
    if let Some((m, m2, _, uses_speed)) = mode_by_id(&led.mode) {
        return Ok((m, m2, uses_speed));
    }
    led.raw
        .map(|[m, m2]| (m, m2, true))
        .ok_or_else(|| format!("modo de LED invalido: {}", led.mode))
}

pub fn apply_profile(profile: u8, s: &ProfileSettings) -> Result<(), String> {
    if profile >= 5 {
        return Err(format!("perfil invalido: {profile}"));
    }
    validate_settings(s)?;
    let (mode_byte, mode2, uses_speed) = led_mode_for(&s.led)?;
    let speed_byte = if uses_speed && s.led.speed > 0 {
        9u8.saturating_sub(s.led.speed.clamp(1, 8))
    } else {
        0
    };
    let pcode = poll_code_for(s)?;
    // estagios 2-5 sempre usam a cor padrao do estagio no LED
    let led_rgb = if s.active_stage >= 1 {
        STAGE_COLORS[s.active_stage.min(4) as usize]
    } else {
        s.led.color
    };
    let mut led_payload = vec![
        led_rgb[0],
        led_rgb[1],
        led_rgb[2],
        mode_byte,
        speed_byte,
        mode2,
        s.led.brightness.min(3),
    ];
    led_payload.truncate(7);

    let mut stage_codes = Vec::with_capacity(5);
    for st in &s.dpi_stages {
        stage_codes.push(stage_code(st)?);
    }

    let _guard = lock_device();
    let path = vendor_path()?;
    let hid = Hid::open(&path)?;
    hid.session(|h| {
        h.write(0x0449 + 8 * profile as u16, &led_payload)?;
        let page = PROFILE_PAGES[profile as usize];
        h.write(page, &[s.active_stage.min(4)])?;
        for (i, st) in s.dpi_stages.iter().enumerate() {
            let code = stage_codes[i];
            let rec = [st.enabled as u8, (code & 0xff) as u8, (code >> 8) as u8, 0, 0];
            h.write(page + 2 + 6 * i as u16, &rec)?;
        }
        h.write(poll_addr(profile), &[pcode])?;
        h.commit()?;
        Ok(())
    })
}

pub fn activate_profile(profile: u8) -> Result<(), String> {
    if profile >= 5 {
        return Err(format!("perfil invalido: {profile}"));
    }
    let _guard = lock_device();
    let path = vendor_path()?;
    let hid = Hid::open(&path)?;
    hid.session(|h| {
        h.write(0x002c, &[profile, 0])?;
        h.commit()?;
        Ok(())
    })
}

// --- perfis salvos localmente ------------------------------------------------

fn config_base() -> Result<PathBuf, String> {
    let base = match std::env::var("XDG_CONFIG_HOME") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => {
            let home = std::env::var("HOME").map_err(|_| "HOME nao definido".to_string())?;
            PathBuf::from(home).join(".config")
        }
    };
    let dir = base.join("m721pro");
    std::fs::create_dir_all(&dir).map_err(|e| format!("criar {}: {e}", dir.display()))?;
    Ok(dir)
}

pub fn profiles_dir() -> Result<PathBuf, String> {
    let dir = config_base()?.join("profiles");
    std::fs::create_dir_all(&dir).map_err(|e| format!("criar {}: {e}", dir.display()))?;
    Ok(dir)
}

fn profile_slug(name: &str) -> Result<String, String> {
    let slug: String = name
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if slug.is_empty() {
        return Err("nome do perfil vazio (use letras, numeros, - ou _)".into());
    }
    Ok(slug)
}

pub fn list_profiles() -> Vec<String> {
    let Ok(dir) = profiles_dir() else { return vec![] };
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let p = e.path();
                    if p.extension().and_then(|x| x.to_str()) == Some("json") {
                        p.file_stem().and_then(|s| s.to_str()).map(str::to_string)
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

pub fn save_profile(name: &str, settings: &ProfileSettings) -> Result<Vec<String>, String> {
    let slug = profile_slug(name)?;
    let dir = profiles_dir()?;
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    // escreve em tmp e renomeia: crash no meio nao corrompe o perfil existente
    let target = dir.join(format!("{slug}.json"));
    let tmp = dir.join(format!(".{slug}.json.tmp"));
    std::fs::write(&tmp, &json).map_err(|e| format!("salvar perfil: {e}"))?;
    std::fs::rename(&tmp, &target).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("salvar perfil: {e}")
    })?;
    Ok(list_profiles())
}

pub fn load_profile(name: &str) -> Result<ProfileSettings, String> {
    let slug = profile_slug(name)?;
    let path = profiles_dir()?.join(format!("{slug}.json"));
    let data = std::fs::read_to_string(&path).map_err(|e| format!("ler {}: {e}", path.display()))?;
    serde_json::from_str(&data).map_err(|e| format!("perfil invalido: {e}"))
}

// --- modos de LED personalizados --------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LedMode {
    pub name: String,
    pub led: Led,
}

fn led_modes_path() -> Result<PathBuf, String> {
    Ok(config_base()?.join("led_modes.json"))
}

pub fn list_led_modes() -> Vec<LedMode> {
    let Ok(path) = led_modes_path() else { return vec![] };
    let Ok(data) = std::fs::read_to_string(path) else { return vec![] };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn save_led_mode(name: &str, led: &Led) -> Result<Vec<LedMode>, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("nome do modo vazio".into());
    }
    if mode_by_id(&led.mode).is_none() {
        return Err(format!("modo de LED invalido: {}", led.mode));
    }
    let mut modes = list_led_modes();
    let entry = LedMode { name: name.to_string(), led: led.clone() };
    match modes.iter_mut().find(|m| m.name.eq_ignore_ascii_case(name)) {
        Some(m) => *m = entry,
        None => modes.push(entry),
    }
    let path = led_modes_path()?;
    let json = serde_json::to_string_pretty(&modes).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &json).map_err(|e| format!("salvar modo: {e}"))?;
    std::fs::rename(&tmp, &path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("salvar modo: {e}")
    })?;
    Ok(modes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_polling_mode_and_dpi() {
        assert_eq!(poll_code(1000), Some(1));
        assert_eq!(poll_code(125), Some(8));
        assert_eq!(poll_hz(4), 250);
        assert_eq!(poll_hz(0), 0);
        let (m, m2, c, s) = mode_by_id("breathing").unwrap();
        assert_eq!((m, m2, c, s), (0x01, 0x04, true, true));
        assert_eq!(mode_id_by_code(1, 2), "steady");
        assert_eq!(code_for_dpi(1000), Some(0x000b));
        assert_eq!(dpi_for_code(0x000b), Some(1000));
    }

    fn settings(stages: Vec<DpiStage>, active_stage: u8) -> ProfileSettings {
        ProfileSettings {
            dpi_stages: stages,
            active_stage,
            polling_hz: 1000,
            polling_raw: None,
            led: Led {
                mode: "steady".into(),
                color: [1, 2, 3],
                speed: 0,
                brightness: 2,
                raw: None,
            },
        }
    }

    #[test]
    fn unknown_values_reuse_raw_codes() {
        let mut stages = vec![DpiStage { enabled: true, dpi: 1000, raw: None }; 5];
        stages[1] = DpiStage { enabled: true, dpi: 0, raw: Some(0x1234) };
        let mut s = settings(stages, 2);
        s.polling_hz = 0;
        s.polling_raw = Some(7);
        s.led.mode.clear();
        s.led.raw = Some([0xaa, 0xbb]);
        assert!(validate_settings(&s).is_ok());
        assert_eq!(stage_code(&s.dpi_stages[1]).unwrap(), 0x1234);
        assert_eq!(poll_code_for(&s).unwrap(), 7);
        assert_eq!(led_mode_for(&s.led).unwrap(), (0xaa, 0xbb, true));
        // valor desconhecido sem raw continua recusado
        let bad = DpiStage { enabled: true, dpi: 0, raw: None };
        assert!(stage_code(&bad).is_err());
    }

    #[test]
    fn rejects_disabled_active_stage() {
        let mut stages = vec![DpiStage { enabled: true, dpi: 1000, raw: None }; 5];
        let mut s = settings(stages.clone(), 1);
        assert!(validate_settings(&s).is_ok());
        stages[1].enabled = false;
        s = settings(stages, 1);
        assert!(validate_settings(&s).is_err());
    }

    #[test]
    fn only_stage_1_color_is_customizable() {
        let saved = Some(vec![[1, 2, 3], [9, 9, 9], [9, 9, 9], [9, 9, 9], [9, 9, 9]]);
        let colors = merge_stage_colors(saved);
        assert_eq!(colors[0], [1, 2, 3]);
        assert_eq!(&colors[1..], &STAGE_COLORS[1..]);
        assert_eq!(colors[3], [255, 0, 255]);
    }
}
