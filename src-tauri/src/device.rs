//! Descoberta e leitura do Redragon M721-Pro (04d9:fc5c) via sysfs/hidraw.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

pub const VID_PID: &str = "000004D9:0000FC5C";
pub const HINT_UDEV: &str = "Sem permissao no hidraw. Instale scripts/70-redragon-m721pro.rules ou rode com sudo.";

#[derive(Clone, Debug, Serialize)]
pub struct InputDev {
    pub name: String,
    pub event: String,
    pub ev: String,
    pub rel: String,
    pub abs: String,
    pub key: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FeatureReport {
    pub id: u8,
    pub payload: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct HidrawDev {
    pub path: PathBuf,
    pub hidraw: String,
    pub hid_id: String,
    pub name: String,
    pub phys: String,
    pub desc_len: usize,
    pub vendor_page: bool,
    pub inputs: Vec<InputDev>,
    pub features: Vec<FeatureReport>,
    pub inputs_reports: Vec<FeatureReport>,
}

pub fn discover() -> Vec<HidrawDev> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir("/sys/class/hidraw") else {
        return out;
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("hidraw") {
            continue;
        }
        let devdir = entry.path().join("device");
        let Ok(uevent) = fs::read_to_string(devdir.join("uevent")) else {
            continue;
        };
        let kv = |key: &str| -> String {
            uevent
                .lines()
                .find_map(|l| l.strip_prefix(&(key.to_string() + "=")))
                .unwrap_or("")
                .to_string()
        };
        let hid_id = kv("HID_ID");
        if !hid_id.ends_with(VID_PID) {
            continue;
        }
        let desc = fs::read(devdir.join("report_descriptor")).unwrap_or_default();
        let (features, inputs_reports, vendor_page) = parse_report_desc(&desc);
        let mut inputs = Vec::new();
        if let Ok(rd) = fs::read_dir(devdir.join("input")) {
            for e in rd.flatten() {
                let p = e.path();
                let iname = read_trim(&p.join("name"));
                let caps = |c: &str| read_trim(&p.join("capabilities").join(c));
                let mut events = Vec::new();
                if let Ok(ev) = fs::read_dir(&p) {
                    for ee in ev.flatten() {
                        let en = ee.file_name().to_string_lossy().to_string();
                        if en.starts_with("event") {
                            events.push(en);
                        }
                    }
                }
                events.sort();
                for ev in events {
                    inputs.push(InputDev {
                        name: iname.clone(),
                        event: format!("/dev/input/{ev}"),
                        ev: caps("ev"),
                        rel: caps("rel"),
                        abs: caps("abs"),
                        key: caps("key"),
                    });
                }
            }
        }
        out.push(HidrawDev {
            path: PathBuf::from(format!("/dev/{name}")),
            hidraw: name,
            hid_id,
            name: kv("HID_NAME"),
            phys: kv("HID_PHYS"),
            desc_len: desc.len(),
            vendor_page,
            inputs,
            features,
            inputs_reports,
        });
    }
    out.sort_by(|a, b| a.hidraw.cmp(&b.hidraw));
    out
}

fn read_trim(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default().trim().to_string()
}

/// Parser minimo de report descriptor HID: extrai Feature/Input reports por ID.
pub fn parse_report_desc(desc: &[u8]) -> (Vec<FeatureReport>, Vec<FeatureReport>, bool) {
    let (mut features, mut inputs) = (Vec::new(), Vec::new());
    let mut vendor_page = false;
    let mut report_size = 0u32;
    let mut report_count = 0u32;
    let mut report_id = 0u8;
    let mut i = 0;
    while i < desc.len() {
        let b = desc[i];
        if b == 0xfe || b == 0xff {
            break; // long item, nao usado neste device
        }
        let size = match b & 3 {
            3 => 4,
            n => n as usize,
        };
        let typ = (b >> 2) & 3;
        let tag = b >> 4;
        let data = &desc[i + 1..(i + 1 + size).min(desc.len())];
        let val: u32 = data
            .iter()
            .enumerate()
            .fold(0u32, |acc, (k, &x)| acc | ((x as u32) << (8 * k)));
        match (typ, tag) {
            (1, 0) => vendor_page = val == 0xFFA0, // Global: Usage Page
            (1, 7) => report_size = val,           // Global: Report Size
            (1, 8) => report_id = val as u8,       // Global: Report ID
            (1, 9) => report_count = val,          // Global: Report Count
            (0, 8) => add_report(&mut inputs, report_id, report_size, report_count),
            (0, 11) => add_report(&mut features, report_id, report_size, report_count),
            _ => {}
        }
        i += 1 + size;
    }
    (features, inputs, vendor_page)
}

/// Acumula bytes de todos os main items que compartilham o mesmo Report ID.
fn add_report(list: &mut Vec<FeatureReport>, id: u8, size: u32, count: u32) {
    let bytes = (size * count / 8) as usize;
    match list.iter_mut().find(|r| r.id == id) {
        Some(r) => r.payload += bytes,
        None => list.push(FeatureReport { id, payload: bytes }),
    }
}

/// HIDIOCGFEATURE(len) = _IOC(_IOC_READ|_IOC_WRITE, 'H', 0x07, len)
#[allow(dead_code)]
fn hidioctl_gfeature(len: usize) -> libc::c_ulong {
    (3u64 << 30 | (len as u64) << 16 | (b'H' as u64) << 8 | 0x07) as libc::c_ulong
}

/// Le um feature report (somente leitura). Retorna payload incluindo o report ID.
#[allow(dead_code)]
pub fn read_feature(path: &Path, id: u8, payload: usize) -> Result<Vec<u8>, String> {
    let cpath = std::ffi::CString::new(path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
    let fd = unsafe { libc::open(cpath.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
    if fd < 0 {
        let e = std::io::Error::last_os_error();
        return Err(if e.kind() == std::io::ErrorKind::PermissionDenied {
            HINT_UDEV.to_string()
        } else {
            format!("open {}: {e}", path.display())
        });
    }
    let len = payload + 1;
    let mut buf = vec![0u8; len];
    buf[0] = id;
    let rc = unsafe { libc::ioctl(fd, hidioctl_gfeature(len), buf.as_mut_ptr()) };
    let err = std::io::Error::last_os_error();
    unsafe { libc::close(fd) };
    if rc < 0 {
        return Err(format!("GET_FEATURE id={id}: {err}"));
    }
    let n = (rc as usize).clamp(1, len);
    buf.truncate(n);
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_vendor_descriptor() {
        let desc: [u8; 106] = [
            0x05, 0x0c, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x01, 0x05, 0x0c, 0x19, 0x00, 0x2a, 0xff,
            0x0f, 0x15, 0x00, 0x26, 0xff, 0x0f, 0x75, 0x10, 0x95, 0x02, 0x81, 0x00, 0x75, 0x08,
            0x95, 0x03, 0x81, 0x01, 0xc0, 0x06, 0xa0, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x02,
            0x09, 0x02, 0x15, 0x00, 0x26, 0xff, 0x00, 0x75, 0x08, 0x95, 0x0f, 0xb1, 0x02, 0x85,
            0x03, 0x09, 0x03, 0x95, 0x3f, 0xb1, 0x02, 0x85, 0x04, 0x09, 0x04, 0x95, 0xff, 0xb1,
            0x02, 0x85, 0x05, 0x09, 0x05, 0x96, 0xff, 0x03, 0xb1, 0x02, 0x85, 0x06, 0x09, 0x06,
            0x96, 0xff, 0x07, 0xb1, 0x02, 0x85, 0x07, 0x09, 0x07, 0x95, 0x07, 0x81, 0x00, 0x85,
            0x08, 0x09, 0x08, 0x95, 0x07, 0x81, 0x00, 0xc0,
        ];
        let (features, inputs, vendor) = parse_report_desc(&desc);
        assert!(vendor);
        let fs: Vec<_> = features.iter().map(|f| (f.id, f.payload)).collect();
        assert_eq!(fs, vec![(2, 15), (3, 63), (4, 255), (5, 1023), (6, 2047)]);
        let is: Vec<_> = inputs.iter().map(|f| (f.id, f.payload)).collect();
        assert_eq!(is, vec![(1, 7), (7, 7), (8, 7)]);
    }

    #[test]
    fn udev_rule_is_70_and_hidraw_only() {
        let rule = include_str!("../../scripts/70-redragon-m721pro.rules");
        let active: Vec<_> = rule.lines().filter(|l| !l.trim_start().starts_with('#')).collect();
        assert_eq!(active.len(), 1);
        assert!(active[0].starts_with("KERNEL==\"hidraw*\""));
        assert!(active[0].contains("TAG+=\"uaccess\""));
        assert!(!rule.contains("SUBSYSTEM==\"input\""));
        assert!(HINT_UDEV.contains("70-redragon-m721pro.rules"));
    }

    #[test]
    fn udev_rule_name_is_70_everywhere() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for f in [
            "README.md",
            "install.sh",
            "scripts/release.sh",
            "src-tauri/tauri.conf.json",
            "packaging/arch/PKGBUILD",
            "ui/index.html",
            "docs/tecnico/05-arquitetura-rust-gui.md",
            "docs/tecnico/06-probing-ao-vivo.md",
            "docs/usuario/instalacao.md",
        ] {
            let c = std::fs::read_to_string(root.join(f)).unwrap();
            assert!(c.contains("70-redragon-m721pro.rules"), "{f} sem 70-redragon-m721pro.rules");
        }
        let conf = std::fs::read_to_string(root.join("src-tauri/tauri.conf.json")).unwrap();
        assert!(!conf.contains("99-redragon-m721pro.rules"));
        let a = std::fs::read_to_string(root.join("scripts/70-redragon-m721pro.rules")).unwrap();
        let b = std::fs::read_to_string(root.join("packaging/arch/70-redragon-m721pro.rules")).unwrap();
        assert_eq!(a, b);
    }
}
