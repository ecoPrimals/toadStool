// SPDX-License-Identifier: AGPL-3.0-or-later
//! Akida NPU launch for mapped `.fbz` models.
//!
//! toadStool stays free of Akida FFI. A helper beside the nest maps the
//! FlatBuffer through the kernel driver (`akida-pcie`, `/dev/akida0`) and
//! returns the class vector. VFIO is not used.

use std::path::{Path, PathBuf};
use std::process::Command;

const PYTHON: &str = "/usr/bin/python3.10";
const PY_LAUNCHER: &str = "/opt/Gaia/data/akida/akida_launch.py";
const RUST_LAUNCHER: &str = "/opt/Gaia/runtime/akida-npu";

/// True when the compiled binary is an Akida `.fbz` (snappy FlatBuffer).
#[must_use]
pub(super) fn looks_like_fbz(binary: &[u8]) -> bool {
    if binary.len() < 8 {
        return false;
    }
    // PTX and SPIR-V are GPU payloads.
    if let Ok(head) = std::str::from_utf8(&binary[..binary.len().min(64)])
        && (head.contains(".version") || head.contains(".target sm_"))
    {
        return false;
    }
    binary[0] != 0x03 || binary[1] != 0x02 || binary[2] != 0x23 || binary[3] != 0x07
}

/// Launch a mapped `.fbz` on the local AKD1000 and return the output bytes.
pub(super) fn launch_fbz(model: &[u8], input: &[u8]) -> Result<(Vec<u8>, String), String> {
    if model.is_empty() {
        return Err("Akida launch needs a non-empty .fbz".into());
    }
    if input.is_empty() {
        return Err("Akida launch needs a non-empty input buffer".into());
    }

    let dir = std::env::temp_dir().join(format!("gaia-akida-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let model_path = dir.join("model.fbz");
    let in_path = dir.join("in.bin");
    let out_path = dir.join("out.bin");
    std::fs::write(&model_path, model).map_err(|e| e.to_string())?;
    std::fs::write(&in_path, input).map_err(|e| e.to_string())?;

    let output = if Path::new(RUST_LAUNCHER).is_file() {
        Command::new(RUST_LAUNCHER)
            .arg("infer")
            .arg(&model_path)
            .arg(&in_path)
            .arg(&out_path)
            .output()
    } else if Path::new(PY_LAUNCHER).is_file() {
        Command::new(PYTHON)
            .arg(PY_LAUNCHER)
            .arg(&model_path)
            .arg(&in_path)
            .arg(&out_path)
            .output()
    } else {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(format!(
            "Akida launcher missing at {RUST_LAUNCHER} or {PY_LAUNCHER}"
        ));
    }
    .map_err(|e| format!("Akida launcher failed to start: {e}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let _ = std::fs::remove_dir_all(&dir);
        return Err(format!("Akida launch failed: {err}{stdout}"));
    }
    let readback = std::fs::read(&out_path).map_err(|e| e.to_string())?;
    let note = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let _ = std::fs::remove_dir_all(&dir);
    Ok((readback, note))
}

/// Whether an Akida launcher and device node are present on this seat.
#[must_use]
pub(super) fn launcher_available() -> bool {
    let helper = PathBuf::from(RUST_LAUNCHER).is_file() || PathBuf::from(PY_LAUNCHER).is_file();
    helper && (Path::new("/dev/akida0").exists() || !crate::gpu_system::discover_akida_npus().is_empty())
}

/// True when the caller asked for the NPU seat.
#[must_use]
pub(super) fn is_npu_mode(mode: &str) -> bool {
    matches!(mode, "akida" | "npu")
}
