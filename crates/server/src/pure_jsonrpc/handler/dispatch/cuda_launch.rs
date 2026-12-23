// SPDX-License-Identifier: AGPL-3.0-or-later
//! CUDA driver launch for coralReef PTX.
//!
//! toadStool stays free of CUDA FFI. The primal launcher beside the nest
//! loads `nvcuda` and runs the PTX on the NVIDIA device.

use std::path::{Path, PathBuf};
use std::process::Command;

const LAUNCHER: &str = r"N:\Gaia\runtime\primal-cuda\bin\cuda_launch.exe";

/// True when the compiled binary is PTX text from coralReef.
#[must_use]
pub(super) fn looks_like_ptx(binary: &[u8]) -> bool {
    let head = std::str::from_utf8(binary).unwrap_or("");
    head.contains(".version") && head.contains(".target sm_")
}

/// Launch PTX on the local NVIDIA driver and return the first buffer readback.
pub(super) fn launch_ptx(
    ptx: &[u8],
    input: &[u8],
    grid: u32,
    block: u32,
) -> Result<(Vec<u8>, String), String> {
    let launcher = Path::new(LAUNCHER);
    if !launcher.is_file() {
        return Err(format!("CUDA launcher missing at {LAUNCHER}"));
    }
    if input.is_empty() {
        return Err("CUDA launch needs a non-empty input buffer".into());
    }

    let dir = std::env::temp_dir().join(format!("gaia-cuda-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ptx_path = dir.join("kernel.ptx");
    let in_path = dir.join("in.bin");
    let out_path = dir.join("out.bin");
    std::fs::write(&ptx_path, ptx).map_err(|e| e.to_string())?;
    std::fs::write(&in_path, input).map_err(|e| e.to_string())?;

    let output = Command::new(launcher)
        .arg(&ptx_path)
        .arg(&in_path)
        .arg(&out_path)
        .arg("main_kernel")
        .arg(grid.to_string())
        .arg(block.to_string())
        .output()
        .map_err(|e| format!("CUDA launcher failed to start: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let _ = std::fs::remove_dir_all(&dir);
        return Err(format!("CUDA launch failed: {err}"));
    }
    let readback = std::fs::read(&out_path).map_err(|e| e.to_string())?;
    let note = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let _ = std::fs::remove_dir_all(&dir);
    Ok((readback, note))
}

/// First resolved buffer payload, if the caller uploaded bytes.
#[must_use]
pub(super) fn first_buffer_bytes(buffers: &serde_json::Value) -> Option<Vec<u8>> {
    let buf = buffers.as_array()?.first()?;
    let data = buf.get("data")?.as_array()?;
    Some(data.iter().map(|v| v.as_u64().unwrap_or(0) as u8).collect())
}

/// Whether the primal CUDA launcher is present on this seat.
#[must_use]
pub(super) fn launcher_available() -> bool {
    PathBuf::from(LAUNCHER).is_file()
}
