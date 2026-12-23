// SPDX-License-Identifier: AGPL-3.0-or-later
//! GPU System Query Helpers
//!
//! Standalone functions for querying GPU devices, memory, and available backends.
//! Detects NVIDIA GPUs via /proc on Linux, falls back to wgpu adapter enumeration
//! on all platforms. Backend discovery is capability-based.

/// Query available GPU devices.
///
/// Linux: detects NVIDIA GPUs via `/proc/driver/nvidia/gpus`.
/// All platforms: falls back to wgpu adapter enumeration for cross-platform coverage.
#[must_use]
pub fn query_gpu_devices() -> Vec<serde_json::Value> {
    let mut devices = Vec::new();

    // wgpu is the portable enumerator. Kernel sysfs, when the OS has it, is
    // reported beside this list rather than replacing it.
    #[cfg(feature = "gpu-discovery")]
    discover_via_wgpu(&mut devices);

    #[cfg(all(target_os = "linux", not(feature = "gpu-discovery")))]
    {
        devices.extend(discover_via_sysfs());
    }

    #[cfg(not(feature = "gpu-discovery"))]
    if devices.is_empty() {
        devices.push(serde_json::json!({
            "index": 0, "id": "none", "backend": "cpu",
            "note": "No GPU detected; gpu-discovery feature not enabled",
        }));
    }

    devices
}

/// Enumerate accelerators from sysfs, whatever driver is bound.
///
/// This replaced a listing of `/proc/driver/nvidia/gpus`, which is populated
/// only by the proprietary NVIDIA module. That found no AMD or Intel GPU at
/// all, and among NVIDIA cards found only those bound to that one driver — on
/// biomeGate, one of four, missing an unbound Titan V and both `vfio-pci`
/// Tesla K80 dies. It also reported the directory name as the device `id` and
/// nothing else, so callers got a PCI address with no model, vendor, or
/// indication of whether the device was answering.
///
/// Liveness is included because it is the one thing a caller cannot recover
/// on its own: a wedged GPU is enumerated, bound, and completely silent.
#[cfg(target_os = "linux")]
fn discover_via_sysfs() -> Vec<serde_json::Value> {
    use toadstool_cylinder::vfio::pci_discovery::{Liveness, scan_accelerators};

    scan_accelerators()
        .into_iter()
        .enumerate()
        .map(|(idx, accel)| {
            serde_json::json!({
                "index": idx,
                "id": accel.bdf(),
                "vendor_id": format!("{:#06x}", accel.device.vendor_id),
                "device_id": format!("{:#06x}", accel.device.device_id),
                "class_code": format!("{:#08x}", accel.device.class_code),
                "backend": accel.device.driver.as_deref().unwrap_or("unbound"),
                "responding": accel.liveness == Liveness::Responding,
            })
        })
        .collect()
}

/// Enumerate GPU adapters via wgpu (cross-platform: Vulkan, DX12, Metal).
#[cfg(feature = "gpu-discovery")]
fn discover_via_wgpu(devices: &mut Vec<serde_json::Value>) {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });
    let adapters = futures::executor::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    for (idx, adapter) in adapters.iter().enumerate() {
        let info = adapter.get_info();
        if info.device_type == wgpu::DeviceType::Cpu {
            continue;
        }
        devices.push(serde_json::json!({
            "index": idx,
            "id": format!("{:#06x}:{:#06x}", info.vendor, info.device),
            "vendor_id": info.vendor,
            "device_id": format!("{:#06x}", info.device),
            "name": info.name,
            "backend": format!("{:?}", info.backend),
            "device_type": format!("{:?}", info.device_type),
            "architecture": architecture_for_pci(info.vendor, info.device),
            "driver": if info.driver.is_empty() { None } else { Some(&info.driver) },
        }));
    }
}

/// Query GPU memory usage via `nvidia-smi` (cross-platform — works on Linux and Windows).
#[must_use]
pub fn query_gpu_memory() -> Vec<serde_json::Value> {
    let mut devices = Vec::new();

    if let Ok(output) = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=index,memory.total,memory.used,memory.free",
            "--format=csv,noheader,nounits",
        ])
        .output()
        && output.status.success()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let parts: Vec<&str> = line.split(',').map(str::trim).collect();
            if parts.len() >= 4 {
                devices.push(serde_json::json!({
                    "index": parts[0], "total_mb": parts[1],
                    "used_mb": parts[2], "free_mb": parts[3],
                }));
            }
        }
    }

    if devices.is_empty() {
        devices.push(serde_json::json!({
            "note": "GPU memory query requires nvidia-smi (available on Linux and Windows with NVIDIA drivers)",
        }));
    }

    devices
}

/// Discover available compute backends at runtime.
///
/// Probes the host for GPU API availability rather than returning a
/// hardcoded list. Capability-based: only reports backends that are
/// actually present on this system.
#[must_use]
pub fn query_available_backends() -> Vec<&'static str> {
    let mut backends = Vec::new();

    #[cfg(feature = "gpu-discovery")]
    {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        let adapters =
            futures::executor::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
        for adapter in adapters {
            let info = adapter.get_info();
            if info.device_type == wgpu::DeviceType::Cpu {
                continue;
            }
            let name = match info.backend {
                wgpu::Backend::Vulkan => "vulkan",
                wgpu::Backend::Dx12 => "dx12",
                wgpu::Backend::Metal => "metal",
                wgpu::Backend::Gl => "gl",
                _ => "wgpu",
            };
            if !backends.contains(&name) {
                backends.push(name);
            }
        }
    }

    if backends.is_empty() {
        backends.push("wgpu-auto");
    }

    if !discover_akida_npus().is_empty() && !backends.contains(&"akida") {
        backends.push("akida");
    }

    backends
}

/// Query SPIR-V codegen safety information for discovered GPUs.
///
/// Returns driver classification, poisoning risk, and transcendental
/// safety per detected GPU so springs can make precision routing
/// decisions without local probing (which risks device poisoning).
///
/// Root cause: naga SPIR-V codegen (not NVVM) — renamed per hotSpring v0.6.30.
/// Absorbed from hotSpring v0.6.26 requirement: expose
/// `nvvm_transcendental_risk` in runtime discovery.
#[must_use]
pub fn query_spirv_codegen_safety() -> serde_json::Value {
    let sysmon_gpus = toadstool_sysmon::discover_gpus();
    let mut entries = Vec::new();

    for gpu in &sysmon_gpus {
        let driver = gpu.driver.as_str();
        let is_nvk = driver.contains("nvk") || driver.contains("nouveau");
        let is_radv = driver.contains("radv");
        let is_nvidia_prop = driver.contains("nvidia") && !is_nvk;

        let poisoning_risk = if is_nvk || is_radv {
            "none"
        } else if is_nvidia_prop {
            "transcendental_only"
        } else {
            "unknown"
        };

        let transcendentals_safe = is_nvk || is_radv;

        let safe_tiers = if is_nvk || is_radv {
            serde_json::json!(["F32", "F64", "F64Precise", "DF64"])
        } else if is_nvidia_prop {
            serde_json::json!(["F32", "F64"])
        } else {
            serde_json::json!(["F32"])
        };

        entries.push(serde_json::json!({
            "card_index": gpu.card_index,
            "pci_slot": gpu.pci_slot,
            "driver": driver,
            "nvvm_poisoning_risk": poisoning_risk,
            "nvvm_transcendental_risk": !transcendentals_safe && is_nvidia_prop,
            "f64_transcendentals_safe": transcendentals_safe,
            "df64_transcendentals_safe": transcendentals_safe,
            "safe_tiers": safe_tiers,
        }));
    }

    if entries.is_empty() {
        for device in query_gpu_devices() {
            let driver = device
                .get("driver")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            let name = device
                .get("name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            let nvidia = driver.to_ascii_lowercase().contains("nvidia")
                || name.to_ascii_lowercase().contains("nvidia");
            entries.push(serde_json::json!({
                "card_index": device.get("index"),
                "name": name,
                "driver": driver,
                "architecture": device.get("architecture"),
                "nvvm_poisoning_risk": if nvidia { "transcendental_only" } else { "unknown" },
                "nvvm_transcendental_risk": nvidia,
                "f64_transcendentals_safe": false,
                "df64_transcendentals_safe": false,
                "safe_tiers": if nvidia { serde_json::json!(["F32", "F64"]) } else { serde_json::json!(["F32"]) },
            }));
        }
    }

    if entries.is_empty() {
        return serde_json::json!({
            "note": "No GPUs detected for NVVM safety classification",
            "devices": [],
        });
    }

    serde_json::json!({
        "devices": entries,
    })
}

/// PCI vendor and device id to the architecture name coralReef compiles for.
#[must_use]
pub fn architecture_for_pci(vendor_id: u32, device_id: u32) -> &'static str {
    match vendor_id {
        0x10DE => match device_id {
            0x1023..=0x103F | 0x1180..=0x11FF => "sm35",
            0x13C0..=0x13FF | 0x1401..=0x147F => "sm50",
            0x15F7..=0x15FF | 0x1B00..=0x1B8F | 0x1C00..=0x1C9F => "sm60",
            0x1D81 | 0x1DB1 | 0x1DB4..=0x1DBA => "sm70",
            0x1E02..=0x1EFF | 0x1F02..=0x1FBF | 0x2182..=0x21FF => "sm75",
            0x20B0..=0x20FF | 0x2204..=0x253F => "sm80",
            0x2684..=0x283F => "sm89",
            0x2900..=0x2FFF => "sm120",
            _ => "sm_unknown",
        },
        0x1002 => match device_id {
            0x73BF | 0x73DF | 0x73FF | 0x7340..=0x73AF => "rdna2",
            0x744C | 0x7448 | 0x7480..=0x749F | 0x7500..=0x751F => "rdna3",
            _ => "gcn",
        },
        0x8086 => "xe",
        _ => "unknown",
    }
}

/// One JSON-RPC health call to a loopback primal. Used when the chair binds TCP.
#[must_use]
pub fn probe_loopback_primal(addr: &str) -> serde_json::Value {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::time::Duration;

    let parsed: SocketAddr = match addr.parse() {
        Ok(parsed) => parsed,
        Err(err) => {
            return serde_json::json!({"addr": addr, "reachable": false, "error": err.to_string()});
        }
    };
    let mut stream = match TcpStream::connect_timeout(&parsed, Duration::from_millis(400)) {
        Ok(stream) => stream,
        Err(err) => {
            return serde_json::json!({"addr": addr, "reachable": false, "error": err.to_string()});
        }
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(800)));
    let req = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"health.check\",\"params\":{}}\n";
    if let Err(err) = stream.write_all(req) {
        return serde_json::json!({"addr": addr, "reachable": false, "error": err.to_string()});
    }
    let mut buf = vec![0u8; 2048];
    match stream.read(&mut buf) {
        Ok(n) if n > 0 => {
            let text = String::from_utf8_lossy(&buf[..n]);
            let healthy = text.contains("\"healthy\":true")
                || text.contains("\"status\":\"operational\"")
                || text.contains("\"status\":\"alive\"")
                || text.contains("\"status\":\"healthy\"");
            serde_json::json!({
                "addr": addr,
                "reachable": true,
                "healthy": healthy,
                "health": text.lines().next().unwrap_or("").chars().take(400).collect::<String>(),
            })
        }
        Ok(_) => serde_json::json!({"addr": addr, "reachable": true, "healthy": false, "error": "empty reply"}),
        Err(err) => serde_json::json!({"addr": addr, "reachable": true, "healthy": false, "error": err.to_string()}),
    }
}

/// Cross-platform inventory: adapters, memory, math peer, compiler peer.
#[must_use]
pub fn query_capability_inventory() -> serde_json::Value {
    let mut devices = query_gpu_devices();
    let npus = discover_akida_npus();
    devices.extend(npus.iter().cloned());
    let compiler = probe_loopback_primal("127.0.0.1:7794");
    let math = probe_loopback_primal("127.0.0.1:7793");
    serde_json::json!({
        "devices": devices,
        "memory": query_gpu_memory(),
        "gpu_count": devices.len().saturating_sub(npus.len()),
        "npu_count": npus.len(),
        "npus": npus,
        "backends": query_available_backends(),
        "kernel_devices": kernel_devices(),
        "math": {
            "primal": "barraCuda",
            "role": "math",
            "probe": math,
        },
        "compiler": {
            "primal": "coralReef",
            "role": "wgpu compiler",
            "probe": compiler,
        },
        "vfio": vfio_inventory(),
    })
}

/// Kernel device nodes, when this OS exposes them. Empty on seats with no sysfs.
#[must_use]
pub fn kernel_devices() -> Vec<serde_json::Value> {
    #[cfg(target_os = "linux")]
    {
        let mut devices = discover_via_sysfs();
        devices.extend(discover_akida_npus());
        devices
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

/// Akida NPUs on this seat. Class 0x0b is a processor, so the GPU accelerator
/// scan misses the AKD1000; enumerate by BrainChip vendor `0x1e7c`.
#[must_use]
pub fn discover_akida_npus() -> Vec<serde_json::Value> {
    #[cfg(target_os = "linux")]
    {
        let mut npus = Vec::new();
        let Ok(entries) = std::fs::read_dir("/sys/bus/pci/devices") else {
            return npus;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let vendor = std::fs::read_to_string(path.join("vendor")).unwrap_or_default();
            if vendor.trim() != "0x1e7c" {
                continue;
            }
            let device = std::fs::read_to_string(path.join("device"))
                .unwrap_or_default()
                .trim()
                .to_string();
            let class = std::fs::read_to_string(path.join("class"))
                .unwrap_or_default()
                .trim()
                .to_string();
            let bdf = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            let driver = std::fs::read_link(path.join("driver"))
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_else(|| "unbound".to_string());
            let name = match device.as_str() {
                "0xbca1" => "Akida AKD1000",
                "0xbca2" => "Akida AKD1500",
                _ => "Akida NPU",
            };
            let node = std::path::Path::new("/dev/akida0").exists();
            npus.push(serde_json::json!({
                "index": npus.len(),
                "id": bdf,
                "bdf": bdf,
                "name": name,
                "vendor_id": "0x1e7c",
                "device_id": device,
                "class_code": class,
                "backend": driver,
                "driver": driver,
                "personality": "akida",
                "kind": "npu",
                "dev_node": if node { "/dev/akida0" } else { "" },
                "responding": node && driver == "akida-pcie",
            }));
        }
        npus
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

/// First Akida PCI address on this seat, if one is present.
#[must_use]
pub fn first_akida_bdf() -> Option<String> {
    discover_akida_npus()
        .first()
        .and_then(|npu| npu.get("bdf"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

/// VFIO hold state. The reply shape is the same on every OS.
#[must_use]
pub fn vfio_inventory() -> serde_json::Value {
    #[cfg(target_os = "linux")]
    {
        let devices: Vec<serde_json::Value> = toadstool_sysmon::discover_gpus()
            .into_iter()
            .filter(|gpu| gpu.driver == "vfio-pci")
            .map(|gpu| {
                serde_json::json!({
                    "pci_slot": gpu.pci_slot,
                    "device_id": format!("{:#06x}", gpu.device_id),
                    "driver": gpu.driver,
                })
            })
            .collect();
        serde_json::json!({
            "available": !devices.is_empty(),
            "device_count": devices.len(),
            "devices": devices,
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        serde_json::json!({
            "available": false,
            "device_count": 0,
            "devices": [],
        })
    }
}

/// Query firmware inventory for detected NVIDIA GPUs.
#[must_use]
pub fn query_firmware_inventory() -> serde_json::Value {
    #[cfg(not(target_os = "linux"))]
    {
        let devices: Vec<serde_json::Value> = query_gpu_devices()
            .into_iter()
            .map(|device| {
                serde_json::json!({
                    "name": device.get("name"),
                    "device_id": device.get("device_id"),
                    "architecture": device.get("architecture"),
                    "firmware_readable": false,
                })
            })
            .collect();
        return serde_json::json!({ "devices": devices });
    }

    #[cfg(target_os = "linux")]
    {
        let sysmon_gpus = toadstool_sysmon::discover_gpus();
        let mut entries = Vec::new();

        for gpu in &sysmon_gpus {
            let driver = gpu.driver.as_str();
            let is_nvidia =
                driver.contains("nvidia") || driver.contains("nvk") || driver.contains("nouveau");

            if is_nvidia {
                let chip = infer_chip_codename(&gpu.pci_slot);
                let inv = nvpmu::FirmwareInventory::probe(&chip);
                entries.push(serde_json::json!({
                    "card_index": gpu.card_index,
                    "pci_slot": gpu.pci_slot,
                    "chip": chip,
                    "compute_viable": inv.compute_viable(),
                    "compute_blockers": inv.compute_blockers(),
                    "needs_software_pmu": inv.needs_software_pmu(),
                    "firmware": serde_json::to_value(&inv).unwrap_or_default(),
                }));
            } else {
                entries.push(serde_json::json!({
                    "card_index": gpu.card_index,
                    "pci_slot": gpu.pci_slot,
                    "note": "Firmware inventory only supported for NVIDIA GPUs",
                }));
            }
        }

        serde_json::json!({ "devices": entries })
    }
}

/// Infer chip codename from PCI device ID via sysfs.
#[cfg(target_os = "linux")]
fn infer_chip_codename(pci_slot: &str) -> String {
    let device_path = toadstool_cylinder::linux_paths::sysfs_pci_device_file(pci_slot, "device");
    let device_id = std::fs::read_to_string(&device_path)
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_default();

    match device_id.as_str() {
        // Volta
        s if s.starts_with("0x1d") => "gv100".to_string(),
        // Turing
        s if s.starts_with("0x1e") || s.starts_with("0x1f") => "tu102".to_string(),
        // Ampere
        s if s.starts_with("0x22") || s.starts_with("0x20") => "ga102".to_string(),
        // Ada Lovelace
        s if s.starts_with("0x26") || s.starts_with("0x27") => "ad102".to_string(),
        _ => format!("unknown-{}", device_id.trim_start_matches("0x")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_gpu_devices_returns_at_least_one() {
        let devices = query_gpu_devices();
        assert!(!devices.is_empty());
    }

    #[test]
    fn test_query_gpu_memory_returns_at_least_one() {
        let memory = query_gpu_memory();
        assert!(!memory.is_empty());
    }

    #[test]
    fn test_query_available_backends_returns_at_least_one() {
        let backends = query_available_backends();
        assert!(!backends.is_empty());
    }

    #[test]
    fn test_query_spirv_codegen_safety_returns_valid_json() {
        let safety = query_spirv_codegen_safety();
        assert!(safety.get("devices").is_some() || safety.get("note").is_some());
    }

    #[test]
    fn test_query_firmware_inventory_returns_valid_json() {
        let inv = query_firmware_inventory();
        assert!(inv.get("devices").is_some());
    }
}

#[cfg(all(test, target_os = "linux"))]
mod sysfs_discovery_tests {
    use super::*;

    /// Every device reported must carry the fields callers rely on, and the
    /// enumeration must be total on hosts with no GPUs.
    #[test]
    fn discovery_reports_complete_records() {
        for d in discover_via_sysfs() {
            assert!(
                d.get("id")
                    .and_then(|v| v.as_str())
                    .is_some_and(|s| !s.is_empty())
            );
            assert!(d.get("vendor_id").is_some());
            assert!(d.get("backend").is_some());
            assert!(
                d.get("responding")
                    .and_then(serde_json::Value::as_bool)
                    .is_some(),
                "liveness must always be stated, never omitted"
            );
        }
    }

    /// Shows what the server reports on this machine.
    #[test]
    fn show_discovered() {
        for d in discover_via_sysfs() {
            eprintln!("  {d}");
        }
    }
}
