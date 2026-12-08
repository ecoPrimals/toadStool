// SPDX-License-Identifier: AGPL-3.0-or-later

// SecurityLevel was supposed to come from cellmembrane-types but was removed
// during consolidation. Defined locally until cellmembrane-types re-exports it.
// Original mapping: Standard→Standard, Enhanced→High, HardwareSecured→Maximum.

use serde::{Deserialize, Serialize};

/// Security level for encryption and key management
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default)]
pub enum SecurityLevel {
    /// No security enforcement
    None,
    /// Standard security (default)
    #[default]
    Standard,
    /// High security — additional checks
    High,
    /// Maximum security — hardware-backed when available
    Maximum,
}

impl SecurityLevel {
    /// Whether this level enforces memory limits
    pub fn enforces_memory_limits(&self) -> bool {
        matches!(self, Self::High | Self::Maximum)
    }
    /// Whether this level requires hardware security
    pub fn requires_hardware(&self) -> bool {
        matches!(self, Self::Maximum)
    }
}

impl std::fmt::Display for SecurityLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => write!(f, "none"),
            Self::Standard => write!(f, "standard"),
            Self::High => write!(f, "high"),
            Self::Maximum => write!(f, "maximum"),
        }
    }
}
