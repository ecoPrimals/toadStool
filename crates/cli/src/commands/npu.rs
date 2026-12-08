// SPDX-License-Identifier: AGPL-3.0-or-later
//! NPU management commands for Akida neuromorphic hardware
//!
//! Gated behind the `npu` feature — wires `akida-driver` + `AkidaNpuDispatch`.
#![cfg(feature = "npu")]

use crate::Result;
use akida_driver::setup::NpuSetup;
use akida_driver::AkidaNpuDispatch;
use clap::{Args, Subcommand};
use toadstool_core::NpuDispatch;

/// Top-level NPU subcommand for Akida hardware management
#[derive(Clone, Subcommand)]
#[command(name = "npu")]
#[command(about = "Manage Akida NPU hardware")]
pub enum NpuCommand {
    /// Setup NPU kernel driver and devices
    Setup(SetupCommand),

    /// Show NPU status (device discovery)
    Status,

    /// List available NPUs
    List,

    /// Leverage path: open AkidaNpuDispatch and print live capabilities
    Leverage,
}

/// Options for the `npu setup` subcommand
#[derive(Clone, Args)]
pub struct SetupCommand {
    /// Skip confirmation prompts
    #[arg(short, long)]
    yes: bool,
}

impl NpuCommand {
    /// Dispatch to the appropriate NPU subcommand handler
    pub fn run(self) -> Result<()> {
        match self {
            Self::Setup(cmd) => cmd.run(),
            Self::Status => show_status(),
            Self::List => list_devices(),
            Self::Leverage => leverage_dispatch(),
        }
    }
}

impl SetupCommand {
    /// Execute the NPU setup command, enabling PCIe devices and kernel modules.
    pub fn run(self) -> Result<()> {
        if !self.yes {
            println!("This will:");
            println!("  - Enable PCIe devices");
            println!("  - Load kernel module (requires pkexec)");
            println!("  - Create /dev/akida* device nodes");
            println!();
            print!("Continue? [y/N] ");
            use std::io::{self, Write};
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;

            if !input.trim().eq_ignore_ascii_case("y") {
                println!("Aborted.");
                return Ok(());
            }
        }

        // Run pure Rust setup (no scripts!)
        let mut setup = NpuSetup::new();
        setup.run()?;

        println!();
        println!("✅ NPU setup complete!");
        println!();
        println!("Next steps:");
        println!("  toadstool npu list      # List available NPUs");
        println!("  toadstool npu status    # Show detailed status");
        println!("  toadstool npu leverage  # Open AkidaNpuDispatch");

        Ok(())
    }
}

fn show_status() -> Result<()> {
    use akida_driver::DeviceManager;

    println!("🧠 Akida NPU Status\n");

    match DeviceManager::discover() {
        Ok(manager) => {
            println!("✅ {} device(s) operational\n", manager.device_count());

            for device in manager.devices() {
                let caps = device.capabilities();
                println!("Device {}: {}", device.index(), device.pcie_address());
                println!("  Path: {}", device.path().display());
                println!("  Chip: {:?}", caps.chip_version);
                println!("  NPUs: {}", caps.npu_count);
                println!("  SRAM: {} MB", caps.memory_mb);
                println!("  PCIe: Gen{} x{}", caps.pcie.generation, caps.pcie.lanes);
                println!();
            }
        }
        Err(e) => {
            println!("❌ No NPU devices accessible: {e}");
            println!();
            println!("Try running: toadstool npu setup");
        }
    }

    Ok(())
}

fn list_devices() -> Result<()> {
    use akida_driver::DeviceManager;

    match DeviceManager::discover() {
        Ok(manager) => {
            println!("Available NPUs:");
            for device in manager.devices() {
                println!(
                    "  {} - {:?} @ {} ({})",
                    device.index(),
                    device.capabilities().chip_version,
                    device.pcie_address(),
                    device.path().display()
                );
            }
        }
        Err(e) => {
            tracing::error!(error = %e, "NPU device discovery failed");
            std::process::exit(1);
        }
    }

    Ok(())
}

fn leverage_dispatch() -> Result<()> {
    println!("🍄 toadStool → AkidaNpuDispatch leverage\n");

    match AkidaNpuDispatch::discover_first() {
        Ok(npu) => {
            let info = npu.info();
            println!("✅ Dispatch bridge LIVE");
            println!("  name:     {}", info.name);
            println!("  vendor:   {}", info.vendor);
            println!("  PEs:      {}", info.processing_elements);
            println!(
                "  memory:   {} MB",
                info.memory_bytes / (1024 * 1024)
            );
            println!("  alive:    {}", npu.is_alive());
            println!("  caps:");
            for cap in &info.capabilities {
                println!("    - {cap:?}");
            }
            if let Ok(mw) = npu.power_mw() {
                println!("  power:    {mw:.1} mW");
            }
        }
        Err(e) => {
            println!("❌ Dispatch bridge failed: {e}");
            println!();
            println!("Silicon still reachable via rustChip:");
            println!("  akida enumerate / akida verify");
            println!("Or setup via: toadstool npu setup --yes");
            return Err(crate::CliError::System(e.to_string()));
        }
    }

    Ok(())
}

#[cfg(all(test, feature = "npu"))]
mod tests {
    use super::*;

    #[test]
    fn setup_command_yes_flag_is_honored() {
        let cmd = SetupCommand { yes: true };
        assert!(cmd.yes);
    }

    #[test]
    fn npu_status_handles_missing_hardware_gracefully() {
        let result = show_status();
        assert!(result.is_ok());
    }
}
