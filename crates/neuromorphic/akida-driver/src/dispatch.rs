// SPDX-License-Identifier: AGPL-3.0-or-later
//! `AkidaNpuDispatch` — bridge from `NpuBackend` to toadStool's `NpuDispatch`.
//!
//! Gated behind the `dispatch` feature so the silicon driver stays usable
//! without pulling toadstool-core. Enable with:
//! `akida-driver = { ..., features = ["dispatch"] }`

use std::borrow::Cow;

use toadstool_core::{
    DispatchResult, NpuCapability, NpuDispatch, NpuDispatchError, NpuInfo, NpuModelHandle,
};

use crate::backend::NpuBackend;
use crate::capabilities::WeightMutationSupport;

/// Adapter: wraps an [`NpuBackend`] as a generic [`NpuDispatch`].
///
/// This is the bridge between toadStool's generic dispatch layer and the
/// Akida-specific driver (VFIO / kernel / userspace / software).
#[derive(Debug)]
pub struct AkidaNpuDispatch {
    info: NpuInfo,
    backend: Box<dyn NpuBackend>,
}

impl AkidaNpuDispatch {
    /// Create from an already-initialized Akida backend.
    #[must_use]
    pub fn from_backend(backend: Box<dyn NpuBackend>) -> Self {
        let caps = backend.capabilities();
        let mut capabilities = vec![NpuCapability::Inference, NpuCapability::PowerMonitoring];

        if caps.weight_mutation != WeightMutationSupport::None {
            capabilities.push(NpuCapability::OnChipLearning);
        }
        if caps.batch.as_ref().is_some_and(|b| b.max_batch > 1) {
            capabilities.push(NpuCapability::BatchInference);
        }
        // Akida is a spiking / event-driven NPU; advertise SNN + reservoir.
        capabilities.push(NpuCapability::SpikingNetwork);
        capabilities.push(NpuCapability::ReservoirComputing);

        let info = NpuInfo {
            name: format!("Akida {:?}", caps.chip_version),
            vendor: "brainchip".to_string(),
            processing_elements: caps.npu_count,
            memory_bytes: u64::from(caps.memory_mb) * 1024 * 1024,
            capabilities,
        };

        Self { info, backend }
    }

    /// Discover and initialize the best available Akida backend for `device_id`.
    ///
    /// # Errors
    /// Returns error if no Akida device is found or initialization fails.
    #[cfg(target_os = "linux")]
    pub fn discover(device_id: &str) -> Result<Self, NpuDispatchError> {
        let backend = crate::select_backend(crate::BackendSelection::Auto, device_id).map_err(
            |e| NpuDispatchError::DeviceNotReady {
                reason: e.to_string(),
            },
        )?;
        Ok(Self::from_backend(backend))
    }

    /// Discover the first PCIe Akida device and open a dispatch handle.
    ///
    /// # Errors
    /// Returns error if discovery or backend init fails.
    #[cfg(target_os = "linux")]
    pub fn discover_first() -> Result<Self, NpuDispatchError> {
        let manager = crate::DeviceManager::discover().map_err(|e| {
            NpuDispatchError::DeviceNotReady {
                reason: e.to_string(),
            }
        })?;
        let device = manager.devices().first().ok_or_else(|| {
            NpuDispatchError::DeviceNotReady {
                reason: "no Akida devices found".into(),
            }
        })?;
        let path = device.path().to_str().ok_or_else(|| {
            NpuDispatchError::DeviceNotReady {
                reason: format!("non-UTF8 device path: {}", device.path().display()),
            }
        })?;
        Self::discover(path)
    }
}

impl NpuDispatch for AkidaNpuDispatch {
    fn info(&self) -> &NpuInfo {
        &self.info
    }

    fn load_model(&mut self, model_data: &[u8]) -> Result<NpuModelHandle, NpuDispatchError> {
        let handle =
            self.backend
                .load_model(model_data)
                .map_err(|e| NpuDispatchError::ModelLoadFailed {
                    reason: e.to_string(),
                })?;
        Ok(NpuModelHandle::new(handle.id()))
    }

    fn dispatch(
        &mut self,
        _model: NpuModelHandle,
        input: Cow<'_, [f32]>,
    ) -> Result<DispatchResult, NpuDispatchError> {
        let start = std::time::Instant::now();
        let output = self
            .backend
            .infer(&input)
            .map_err(|e| NpuDispatchError::DispatchFailed {
                reason: e.to_string(),
            })?;
        let latency_us = u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX);

        let power_mw = self.backend.measure_power().ok();

        Ok(DispatchResult {
            output,
            latency_us,
            power_mw,
        })
    }

    fn power_mw(&self) -> Result<f32, NpuDispatchError> {
        self.backend
            .measure_power()
            .map_err(|e| NpuDispatchError::DispatchFailed {
                reason: e.to_string(),
            })
    }

    fn is_alive(&self) -> bool {
        self.backend.is_ready()
    }
}

#[cfg(all(test, feature = "test-mocks"))]
mod tests {
    use super::*;
    use crate::SyntheticNpuBackend;
    use toadstool_core::NpuCapability;

    #[test]
    fn from_synthetic_advertises_akida_caps() {
        let backend = Box::new(SyntheticNpuBackend::coverage_default());
        let npu = AkidaNpuDispatch::from_backend(backend);
        let info = npu.info();
        assert!(info.name.contains("Akida"));
        assert_eq!(info.vendor, "brainchip");
        assert_eq!(info.processing_elements, 80);
        assert!(npu.supports(NpuCapability::Inference));
        assert!(npu.supports(NpuCapability::BatchInference));
        assert!(npu.supports(NpuCapability::SpikingNetwork));
        assert!(npu.is_alive());
    }

    #[test]
    fn synthetic_roundtrip_infer() {
        let backend = Box::new(SyntheticNpuBackend::coverage_default());
        let mut npu = AkidaNpuDispatch::from_backend(backend);
        let handle = npu.load_model(&[0u8; 16]).expect("load");
        let result = npu
            .dispatch(handle, Cow::Borrowed(&[1.0, 2.0, 3.0]))
            .expect("infer");
        assert_eq!(result.output, vec![1.0, 2.0, 3.0]);
        assert!(result.power_mw.is_some());
    }
}
