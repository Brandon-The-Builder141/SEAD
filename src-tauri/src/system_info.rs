use serde_json::json;
use sysinfo::{System, SystemExt};

pub fn get_system_info() -> serde_json::Value {
    let mut sys = System::new_all();
    sys.refresh_all();

    let cpu_cores = sys.cpus().len() as u32;
    let total_memory_mb = (sys.total_memory() / 1024 / 1024) as u32;

    json!({
        "cpu_cores": cpu_cores,
        "total_memory_mb": total_memory_mb,
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
    })
}

