// SPDX-License-Identifier: AGPL-3.0-or-later
//! Discovery engine configuration

use serde::{Deserialize, Serialize};
use std::time::Duration;

const DEFAULT_CACHE_TTL_SECS: u64 = 300;
const DEFAULT_DISCOVERY_TIMEOUT_SECS: u64 = 30;
const DEFAULT_RETRY_DELAY_SECS: u64 = 1;

fn default_true() -> bool { true }
fn default_cache_ttl_secs() -> u64 { DEFAULT_CACHE_TTL_SECS }
fn default_timeout_secs() -> u64 { DEFAULT_DISCOVERY_TIMEOUT_SECS }
fn default_interval() -> u64 { 30 }
fn default_max_services() -> usize { 100 }
fn default_retries() -> u32 { 3 }

/// Service discovery engine configuration.
///
/// Canonical fields from cellmembrane-types DiscoveryConfig:
/// methods, interval_secs, timeout_secs, max_services, cache_enabled,
/// cache_ttl_secs, retries, enable_ipv6, fallbacks.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceDiscoveryConfig {
    /// Enable caching of discovered services.
    #[serde(default = "default_true")]
    pub enable_cache: bool,
    /// Whether caching is enabled (canonical alias).
    #[serde(default = "default_true")]
    pub cache_enabled: bool,
    /// Cache TTL.
    #[serde(skip)]
    pub cache_ttl: Duration,
    /// Cache TTL in seconds.
    #[serde(default = "default_cache_ttl_secs")]
    pub cache_ttl_secs: u64,
    /// Default discovery timeout.
    #[serde(skip)]
    pub default_timeout: Duration,
    /// Timeout in seconds.
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    /// Discovery refresh interval in seconds.
    #[serde(default = "default_interval")]
    pub interval_secs: u64,
    /// Maximum services to discover.
    #[serde(default = "default_max_services")]
    pub max_services: usize,
    /// Number of retry attempts (legacy field name).
    #[serde(default = "default_retries")]
    pub retry_attempts: u32,
    /// Number of retries (canonical name).
    #[serde(default = "default_retries")]
    pub retries: u32,
    /// Retry delay.
    #[serde(skip)]
    pub retry_delay: Duration,
    /// Discovery methods (e.g. "mdns", "dns-sd", "static").
    #[serde(default)]
    pub methods: Vec<String>,
    /// Fallback endpoints keyed by capability name.
    #[serde(default)]
    pub fallbacks: std::collections::HashMap<String, String>,
    /// Enable IPv6 discovery.
    #[serde(default)]
    pub enable_ipv6: bool,
}

impl Default for ServiceDiscoveryConfig {
    fn default() -> Self {
        Self {
            enable_cache: true,
            cache_enabled: true,
            cache_ttl: Duration::from_secs(DEFAULT_CACHE_TTL_SECS),
            cache_ttl_secs: DEFAULT_CACHE_TTL_SECS,
            default_timeout: Duration::from_secs(DEFAULT_DISCOVERY_TIMEOUT_SECS),
            timeout_secs: DEFAULT_DISCOVERY_TIMEOUT_SECS,
            interval_secs: 30,
            max_services: 100,
            retry_attempts: 3,
            retries: 3,
            retry_delay: Duration::from_secs(DEFAULT_RETRY_DELAY_SECS),
            methods: vec!["mdns".to_string()],
            fallbacks: std::collections::HashMap::new(),
            enable_ipv6: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_sane_values() {
        let config = ServiceDiscoveryConfig::default();
        assert!(config.enable_cache);
        assert_eq!(config.cache_ttl, Duration::from_secs(300));
        assert_eq!(config.default_timeout, Duration::from_secs(30));
        assert_eq!(config.retry_attempts, 3);
        assert_eq!(config.retry_delay, Duration::from_secs(1));
    }

    #[test]
    fn config_is_cloneable() {
        let config = ServiceDiscoveryConfig::default();
        let cloned = config.clone();
        assert_eq!(cloned.retry_attempts, config.retry_attempts);
    }

    #[test]
    fn config_is_debuggable() {
        let config = ServiceDiscoveryConfig::default();
        let debug = format!("{config:?}");
        assert!(debug.contains("enable_cache"));
        assert!(debug.contains("cache_ttl"));
    }

    #[test]
    fn config_fields_are_mutable() {
        let config = ServiceDiscoveryConfig {
            enable_cache: false,
            retry_attempts: 10,
            cache_ttl: Duration::from_secs(60),
            cache_ttl_secs: 60,
            ..Default::default()
        };
        assert!(!config.enable_cache);
        assert_eq!(config.retry_attempts, 10);
        assert_eq!(config.cache_ttl, Duration::from_secs(60));
    }
}
