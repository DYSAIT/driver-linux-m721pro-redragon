#[path = "../device.rs"]
mod device;
#[path = "../dpi_table.rs"]
mod dpi_table;
#[path = "../protocol.rs"]
mod protocol;

use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| "/dev/hidraw2".into());
    let path = Path::new(&path);
    let devs = device::discover();
    let Some(dev) = devs.iter().find(|d| d.path == path) else {
        eprintln!("dispositivo nao encontrado em {}", path.display());
        return ExitCode::FAILURE;
    };
    match args.next().as_deref() {
        Some("stream") => {
            let secs: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(8);
            return stream(path, secs);
        }
        Some("state") => {
            return match protocol::read_state() {
                Ok(st) => {
                    println!("{}", serde_json::to_string_pretty(&st).unwrap());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("ERRO: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("led") => {
            let rgb: Vec<u8> = (0..3)
                .filter_map(|_| args.next()?.parse().ok())
                .collect();
            if rgb.len() != 3 {
                eprintln!("uso: probe <hidraw> led R G B");
                return ExitCode::FAILURE;
            }
            return match led_color([rgb[0], rgb[1], rgb[2]]) {
                Ok(st) => {
                    println!("{}", serde_json::to_string_pretty(&st).unwrap());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("ERRO: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        _ => {}
    }
    let mut failed = false;
    for f in &dev.features {
        for pass in 1..=2 {
            match device::read_feature(path, f.id, f.payload) {
                Ok(bytes) => {
                    let nz = bytes.iter().filter(|&&b| b != 0).count();
                    let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
                    println!("feature id={} pass={} ({} bytes, {} nao-zero): {}", f.id, pass, bytes.len(), nz, hex.join(" "));
                }
                Err(e) => {
                    eprintln!("feature id={}: ERRO {e}", f.id);
                    failed = true;
                    break;
                }
            }
        }
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

fn led_color(rgb: [u8; 3]) -> Result<protocol::DeviceState, String> {
    let st = protocol::read_state()?;
    let p = st.active_profile as usize;
    let mut s = st.profiles[p].clone();
    s.led.color = rgb;
    protocol::apply_profile(st.active_profile, &s)?;
    protocol::read_state()
}

fn stream(path: &Path, secs: u64) -> ExitCode {
    let cpath = match std::ffi::CString::new(path.to_string_lossy().as_bytes()) {
        Ok(c) => c,
        Err(e) => { eprintln!("{e}"); return ExitCode::FAILURE; }
    };
    let fd = unsafe { libc::open(cpath.as_ptr(), libc::O_RDONLY | libc::O_NONBLOCK | libc::O_CLOEXEC) };
    if fd < 0 {
        eprintln!("open {}: {}", path.display(), std::io::Error::last_os_error());
        return ExitCode::FAILURE;
    }
    let start = Instant::now();
    let mut buf = [0u8; 64];
    println!("lendo {} por {}s (Ctrl+C para sair)", path.display(), secs);
    while start.elapsed() < Duration::from_secs(secs) {
        let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n > 0 {
            let hex: Vec<String> = buf[..n as usize].iter().map(|b| format!("{b:02x}")).collect();
            println!("input ({}B): {}", n, hex.join(" "));
        } else {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    unsafe { libc::close(fd) };
    ExitCode::SUCCESS
}
