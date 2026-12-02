# DEBT — page 2 of 4

integration (primal manager lifecycle, storage artifacts),
WASM (component model registry/core).
Files: `scripts/run-coverage.sh` (local). CI runs fmt/clippy/lib tests only — no llvm-cov in pipeline yet.


## Evolved Debt (monitoring)

Substantially improved in recent iterations; track remaining follow-ups and closure criteria (three items).

### D-SANDBOX-SIMULATION — EVOLVED S203s
**Crate**: `security/sandbox` | **Module**: `linux/`
Linux sandbox operations now use real `rustix` mount/unmount, capability probing at
manager construction, `/proc` + cgroup v2 parsing for `monitor_sandbox`, optional
seccomp-BPF baseline via `seccompiler` when the `seccomp` feature is enabled (default),
and on-disk log collection under `TOADSTOOL_SANDBOX_LOG_DIR` or `DEFAULT_SANDBOX_LOG_DIR`
(see `linux/constants.rs`). **Graceful degradation**: without `CAP_SYS_ADMIN`, `setup_mount`
returns structured `SecurityError::PermissionDenied` (no fake success); seccomp install
failures log a warning and continue; missing PID or proc nodes yield zeros with warnings.
Files: `linux/mod.rs`, `linux/proc.rs`, `linux/privilege.rs`, `linux/constants.rs`.

### D-FUZZ-TARGETS-UNSAFE — EVOLVED S203p
**Crate**: `runtime/gpu` | Scope: `unified_memory/buffer/access.rs`
**S203p**: `gpu_buffer_access` libFuzzer target (`fuzz/fuzz_targets/gpu_buffer_access.rs`) drives
`UnifiedBuffer` allocation + `fuzz_exercise_cpu_slice_views` (feature `fuzz` on `toadstool-runtime-gpu`)
against the CPU unified-memory backend — exercises `NonNull::as_ref` / `as_mut` after `validate_cpu_ptr`.
**Remaining**: extended campaigns / sanitizer triage; optional `NonNull::slice_from_raw_parts` refactors.
Files: `buffer/access.rs`, `fuzz/Cargo.toml`, `fuzz/fuzz_targets/gpu_buffer_access.rs`.

### D-FUZZ-TARGETS — EVOLVED S203p (proptest bridge; seeds still open)
**Scope**: Workspace | **Dir**: `fuzz/`
Four fuzz targets (S197 + `gpu_buffer_access` S203p); **CI smoke** runs each with `cargo fuzz run`
(2min/target, nightly). **S203p**: proptest strategies — `toadstool::proptest_strategies` (`WorkloadType`,
`ResourceRequirements`), `hw-learn::proptest_strategies` (`InitRecipe`), with round-trip / dry-run tests.
**Remaining**: seed corpus from real JSON-RPC traffic, long-running fuzz campaigns beyond CI smoke.
Files: `fuzz/Cargo.toml`, `fuzz/fuzz_targets/*.rs`, `crates/core/toadstool/src/proptest_strategies.rs`,
`crates/core/hw-learn/src/proptest_strategies.rs`, `.github/workflows/ci.yml`.


## S321 Resolved Debt

- **D-ENV-CENTRALIZE**: 3 raw `std::env::var("...")` literals migrated to `socket_env` constants:
  `TOADSTOOL_HEADLESS` (existing constant, wired), `TOADSTOOL_RM_TRIGGER_BIN` (new),
  `TOADSTOOL_FORENSICS_LOG` (new). Zero production raw env strings remaining.
- **D-DURATION-DEDUP**: 4× duplicate `from_millis(50)` CPU probe unified to shared
  `toadstool_common::constants::timeouts::CPU_USAGE_SAMPLE_WINDOW`. Named 8 additional
  inline Duration literals: `DEFAULT_ESTIMATED_DURATION`, `KMSG_READ_BACKOFF`,
  `DEVICE_LOST_SETTLE`, `FECS_UNHALT_SETTLE`, `FECS_CTXSW_INIT_SETTLE`, `SBR_RESET_SETTLE`,
  `UDEV_POLL_INTERVAL`, `POOL_RETRY_BACKOFF`.
- **D-DEP-UNIFY**: Workspace-unified 4 deps: `bytes` (specialty `"1.0"` → workspace `1.11.1`),
  `ruzstd` (cylinder + secure_enclave `"0.8"` → workspace), `serialport` (edge + specialty +
  display `"4.3"` → workspace), `ndarray` (akida-reservoir + performance + analytics `"0.16"` →
  workspace). Zero non-workspace version drift remaining.
- **D-REAGENT-REFACTOR**: `cylinder/vfio/reagent/mod.rs` (704L at 750L gate) smart-refactored
  into 3 modules: `mod.rs` (420L types + manifest + discovery), `capture.rs` (230L pipeline +
  helpers), `mmiotrace.rs` (92L distillation). All re-exports preserved, zero external API change.

## Recently Resolved (S203t)

Closed in this register cycle; kept here for traceability (two items).

### D-PLUGIN-SIMULATE — RESOLVED S203q
**Crate**: `core/toadstool` | **Feature**: `plugin-loading` (optional; default off so tests without `.so` stay green)
Real dynamic loading via `libloading`: `plugin_system/abi.rs` defines `PLUGIN_ABI_VERSION`, `PluginVTable`,
and symbol types; `plugin_system/ffi_loader.rs` resolves `plugin_init`, `plugin_version`, optional
`plugin_name`, validates ABI, runs `on_load` / `on_unload`. `PluginManager` keeps `HashMap<PluginId, LoadedPlugin>`
and drops the library on unload. Typed errors: `PluginError::SymbolNotFound`, `PluginError::PluginAbiMismatch`.
Without the feature, hosts log once and keep simulated load/unload. **Unsafe** is confined to `ffi_loader`;
crate root uses `#![deny(unsafe_code)]` (not `forbid`) so the loader can use `extern "C"` calls.

### D-TARPC-PHASE3-BINARY — RESOLVED S203q
**Crate**: `integration/protocols` | **Features**: `tarpc-transport` + `binary-transport`
`TransportType::Binary` selects `BinaryTrpcTransport`: 8-byte `TSB1` + big-endian protocol version
handshake, then length-delimited MessagePack frames via `tarpc::serde_transport` + `tokio_serde::formats::SymmetricalMessagePack`
(`rmp-serde`). TCP uses `address`:`port`; Unix uses `endpoint.path`. If handshake or binary round-trip
fails (non-Rust / legacy peer), falls back to existing JSON-RPC [`TRpcTransport`] on the same logical
endpoint (`transport` forced to `TRpc`). `TRpcTransport` JSON-RPC path unchanged.


## Known Limitations (not actionable debt)

### D-ASYNC-DYN-MARKERS — RESOLVED S203s (stadial parity gate cleared)
**Scope**: Workspace — `async-trait` crate fully removed and banned in `deny.toml`.
**Resolution (S203r)**: All ~91 `#[async_trait]` annotations evolved to manual
`Pin<Box<dyn Future>>` or native AFIT.
**Resolution (S203s)**: Stadial parity gate cleared. ~32 finite-implementor traits
converted from `dyn Trait` dispatch to **enum dispatch + RPITIT**. ~864 `Pin<Box<dyn Future>>`
cascaded away. `RuntimeEngine` genericized across 7 runtime crates with dispatch enum in
server crate. Remaining `dyn` usages (24) are justified unbounded: infant discovery plugin
registry (`EndpointSource`, `SubstrateDetector`), `PrimalIntegration`, `MessageHandler`,
testing utilities (`Generator<T>`, `RandomNumberGenerator`).
**Evolution history**: S203j migrated 13 zero-dyn traits to native AFIT (freed 8 crates).
S203n closed at dyn-ceiling (158 annotations). S203r completed full deprecation across
all remaining 32 dyn-constrained traits using manual future boxing.

## S203q Resolved Debt (BYOB cgroup/`proc` metrics + workload JSON-RPC client)

### D-BYOB-RESOURCE-SIM — RESOLVED S203q
**Crate**: `core/toadstool` | **Files**: `byob/resource_metrics.rs`, `byob/byob_impl/mod.rs`, `byob/deployment.rs`
`ResourceMetricsReader` reads cgroup v2 when available (`memory.current`, `memory.max` for telemetry,
`cpu.stat` `usage_usec`, `io.stat` aggregate rbytes/wbytes), then falls back to `/proc/[pid]/stat` (utime+stime
ticks), `/proc/[pid]/status` (VmRSS), and `/proc/[pid]/net/dev` (non-`lo` RX/TX bytes). Last resort:
spec-based simulation with `tracing::warn!`. `ActiveDeployment` stores `ResourcePollState` for CPU and
network deltas between polls. Pure Rust string parsers covered by synthetic unit tests.

### D-WORKLOAD-CLIENT-IPC — RESOLVED S203q
**Crate**: `toadstool-client` | **File**: `client/core.rs`
`submit_workload` dispatches `execution.submit_native` / `execution.submit_container` / `execution.submit_wasm` /
`execution.submit_python` / `execution.submit_custom` via existing `UnixJsonRpcClient`; `get_execution_status`
calls `execution.status` with `workload_id`/`execution_id`. Public `execution_submit_method` maps `WorkloadType` → JSON-RPC method name; submit params JSON includes serialized workload
fields (`timeout_secs` in place of `Duration`). Successful submits cache `ExecutionInfo` in `active_executions`.

## S203p Resolved Debt (Env Interning Complete + Coverage Wave 3)

### D-ENV-INTERN-COMPLETE — RESOLVED S203p
**Scope**: 7 files (6 env_overrides + defaults.rs), ~55 new constants
All `TOADSTOOL_*` env var string literals across config env_overrides now use
`socket_env::*` constants. Added constants for resources (4), logging (10),
runtime (10), security (13), features (14), and app (2). Plus remaining call
sites in `defaults.rs`.

### D-COVERAGE-PURE-LOGIC — RESOLVED S203p
**Scope**: 6 production modules, +21 tests
Tests for: platform path resolution (PathEnv construction, XDG/HOME fallbacks),
semantic method registration (lookup, duplicates), resource optimizer cost/allocation
(bottleneck detection, parallelization, benefit ranking), resource estimator
(topological sort, diamond DAG, cycle detection), workload routing defaults
(crossover thresholds, pattern matching).

## S203o Resolved Debt (Testability Refactors + Stub Evolution Wave 2)

### D-MIXED-IO-LOGIC — RESOLVED S203o
**Scope**: 5 production modules with mixed I/O + computation
Extracted pure parsers from I/O-coupled functions to enable unit testing:
- `detection.rs`: `parse_meminfo_kb`, `estimate_storage_bandwidth`, `parse_net_speed_mbps`, `mbps_to_bytes_per_sec`
- `gpu.rs`: `parse_nvidia_information`, `parse_drm_uevent`, `infer_gpu_model_from_ids`
- `defaults.rs`: `parse_resolv_conf`
- `storage.rs`: `parse_df_available`, `classify_rotational`
- `linux.rs`: `parse_kernel_version`
+38 tests for pure helpers.

### D-MONITORING-SYNTHETIC — RESOLVED S203o
**Scope**: `management/monitoring/reporting.rs`
`get_system_resources` evolved from hardcoded values (10 GiB storage, 0% CPU)
to real host queries: `toadstool_sysmon` for CPU/memory, `rustix::statvfs`
for root FS, `load_average` fallback chain. `start_monitoring` now registers
workload IDs in a real `HashSet`.

### D-STORAGE-FAKE-SUCCESS — RESOLVED S203o
**Scope**: `integration/storage/artifacts.rs`
`store_artifact` RPC failure path changed from `StorageStatus::Success`
(misleading) to new `StorageStatus::LocalOnly` variant.

### D-SYSFS-HARDCODING-WAVE4 — RESOLVED S203o
**Scope**: 5 files
New sysfs constants: `CLASS_DRM`, `CLASS_AKIDA`, `CLASS_GPIO`, `FS_SELINUX_ENFORCE`.
New env constants: `TOADSTOOL_PORT`, `REQUEST_TIMEOUT`, `DNS_RESOLVERS`,
`BASE_DOMAIN`, `ENV`, `DEBUG`, `LOG_LEVEL`, `DATA_DIR`, `CACHE_DIR`,
`ENABLE_PRIMAL_CAPABILITIES`, `PRIMAL_HEARTBEAT_INTERVAL`.

## S203m Resolved Debt (Deep Debt Execution: Stub Evolution + Hardcoding Sweep)

### D-SYSFS-HARDCODING-WAVE3 — RESOLVED S203m
**Scope**: 8 production files
Raw `/proc/`, `/sys/` path literals centralized to `platform_paths::{procfs,sysfs}` constants.
Added `procfs::VERSION`, `sysfs::CLASS_BLUETOOTH`, `sysfs::BLOCK`, `sysfs::CLASS_NET`,
`sysfs::CLASS_DMI_ID_PRODUCT_NAME`, `sysfs::BLOCK_SDA_QUEUE_ROTATIONAL`,
`sysfs::BUS_USB_DEVICES`, `sysfs::BUS_BLUETOOTH_DEVICES`, `procfs::NET_IF_INET6`.
Files: `bluetooth.rs`, `layer_adaptation/detection.rs`, `linux.rs`, `detector.rs`,
`memory.rs`, `storage.rs`, `reporting.rs`, `discovery.rs`.

### D-ENV-INTERN-WAVE3 — RESOLVED S203m
**Scope**: 5 server/CLI/core modules
Raw env var string literals centralized to `socket_env::*` constants. Added `HOME`,
`TOADSTOOL_NODE_ID`, `PRIMAL_SOCKET`, `TOADSTOOL_TCP_IDLE_TIMEOUT_SECS`, `FAMILY_SEED`,
plus ~15 cloud detection env vars (AWS/GCP/Azure).
Files: `unibin/format.rs`, `unibin/mod.rs`, `tcp.rs`, `jsonrpc_server.rs`, `detector.rs`.

### D-EDGE-DISCOVERY-STUBS — RESOLVED S203m
**Scope**: `runtime/edge` (3 modules)
USB discovery: real sysfs enumeration (`/sys/bus/usb/devices/`) with vendor/product/manufacturer.
Bluetooth discovery: real sysfs enumeration of BT devices via adapter scan.
Network IPv6: reads `/proc/net/if_inet6` for link-local addresses.
All gracefully degrade to empty Vec on non-Linux/permission errors.

### D-SCHEDULER-SILENT-OK — RESOLVED S203m
**Scope**: `distributed/universal/scheduler.rs`
`schedule_job` now calls `UniversalJobQueue::add_job`, which inserts into
per-priority queues (was metadata-only). `schedule_local_job` logs post-enqueue
local scheduling telemetry instead of silently returning `Ok(())`.

### D-UNSAFE-SAFETY-DOCS — RESOLVED S203m
**Scope**: `hw-safe`, `runtime/gpu`
Improved SAFETY documentation on all `unsafe` blocks in `contiguous.rs` (2 sites),
`access.rs` (2 sites). Added `debug_assert!` pre-conditions for alignment and size.
Documented all `unsafe impl Send/Sync` in `exclusive_ptr.rs`, `backend.rs` (GpuPtr),
`threading.rs` (UnifiedBuffer) with structured invariant reasoning.

## S203k Resolved Debt (Deep Debt Execution: Comprehensive Evolution Pass)

### D-NET-CONFIG-VALIDATION — RESOLVED S203k
**Scope**: `cli/network_config/configurator` (5 modules)
Empty `apply_*` functions evolved with explicit "deferred to orchestration layer" debug
messages. Empty `validate_*` functions evolved with structural validation: circuit breaker
thresholds, health check intervals, DNS timeout/server validation, auth method checks,
PKI/audit/isolation field validation, traffic management percentages, port range ordering.
Files: `reliability.rs`, `security.rs`, `traffic.rs`, `service_mesh.rs`, `discovery.rs`.

### D-ENV-INTERN-WAVE2 — RESOLVED S203k
**Scope**: Workspace (6 modules, ~40+ raw strings)
Remaining raw env var string literals centralized to `socket_env::*` constants. Added
`TOADSTOOL_COORDINATION_URL/PORT`, `TOADSTOOL_SECURITY_URL/PORT`, `TOADSTOOL_STORAGE_URL/PORT`,
`TOADSTOOL_SONGBIRD_PORT`, discovery/bind/auth/endpoint constants. Wired in
`primal_discovery_complete`, `infant_discovery/fallback`, `distributed/scheduler`,
`server/unibin/execution`, `integration/security/discovery`.
Files: `socket_env.rs`, 6 consumer modules.

### D-HTTP-PROTOCOL-LITERAL — RESOLVED S203k
**Scope**: Workspace (7 modules)
Raw `"http://"` in `format!` URLs replaced with `HTTP_PROTOCOL` constant from
`toadstool_common::constants::network`. Added `UNIX_SOCKET_URL_SCHEME` (`"unix"`) and
`UNIX_SOCKET_URL_PREFIX` (`"unix://"`) constants for Unix socket URL handling.
Files: `network.rs`, `primal_discovery_mdns.rs`, `primal_discovery_complete/mod.rs`,
`discovery_defaults.rs`, `discovery_engine/mod.rs`, `zero_config/service_discovery.rs`,
`ecosystem_network.rs`, `config/types/network.rs`.

### D-ERROR-SWALLOW — RESOLVED S203k
**Scope**: 4 production paths
`.unwrap_or_default()` silent error swallowing evolved to `tracing::warn!` + fallback:
`agents/manager.rs` (list_agents/list_models), `monitoring/platform.rs` (proc I/O reads),
`pipeline.rs` (serde serialization), `hw_learn/status.rs` (recipe store open).
Files: 4 handler/service modules.

### D-DEAD-CODE-LINT — RESOLVED S203k
**Scope**: 4 crates
`#[allow(dead_code)]` evolved to `#[cfg_attr(not(test), expect(dead_code, reason = "..."))]`
with documented reasons: `load_balancer.rs` (retry policy), `internal.rs` (ML selection),
`mdns/service.rs` (reconfig path). `background/mod.rs` unused import cleaned via
`#[cfg(test)]` gating.

### D-LARGE-FILE-REFACTOR-S203K — RESOLVED S203k
**Scope**: 4 production files across 3 crates
Smart refactoring (not line splits) into cohesive submodules:
- `edge/platforms/arduino.rs` (679L) → directory module: `device.rs`, `serial.rs`,
  `deploy.rs`, `edge_device.rs` (4 submodules)
- `edge/discovery.rs` (644L) → directory module: `serial.rs`, `network.rs`, `usb.rs`,
  `bluetooth.rs`, `mdns.rs` (5 strategy modules)
- `crypto_lock/access_control/manager.rs` (601L) → extracted `validation.rs`
  (delegation validation, resource limits, chain depth)
- `security/policies/manager.rs` (546L) → extracted `cache.rs` (CachedPolicy, TTL)
  and `composition.rs` (merge/compose helpers)

### D-ACTIVE-DEBT-CATALOG — RESOLVED S203k
Cataloged 5 previously-undocumented active debt items with D- prefix:
`D-SANDBOX-SIMULATION`, `D-PLUGIN-SIMULATE`, `D-BYOB-RESOURCE-SIM`,
`D-WORKLOAD-CLIENT-IPC`, `D-HW-LEARN-VERIFY`. (`D-BYOB-RESOURCE-SIM` and
`D-WORKLOAD-CLIENT-IPC` closed **S203q**.)

## S203j Resolved Debt (Deep Debt Execution: Idiomatic Evolution Pass)

### D-ASYNC-WAVE3-ZERO-DYN — RESOLVED S203j
**Scope**: Workspace | **Audit**: primalSpring async-trait migration (Class 4)
Migrated 6 zero-dyn traits to native `async fn` in trait: `HealthMonitor` (byob),
`SwapExecutor`, `DeviceDiscovery`, `HealthProbe` (glowplug), `CrossCompilationToolchain`
(specialty, +3 impls), `GpuDiscovery` (gpu). 10 annotations removed. 5 crates freed
from `async-trait` dep (`glowplug`, `monitoring`, `native`, `integration/security`;
`container` → dev-dep). All use `#[expect(async_fn_in_trait)]` with documented reasons.
Files: `byob/health_monitor.rs`, `glowplug/{swap,discovery,health}.rs`,
`specialty/{types/cross_compilation,cross_compilation}.rs`, `gpu/glowplug/discovery.rs`,
5× `Cargo.toml`.

### D-UNSAFE-LINT-NVPMU — RESOLVED S203j
**Crate**: `nvpmu` | **Audit**: unsafe code audit
Removed 4 redundant `#[allow(unsafe_code)]` attributes from `init.rs` functions that
contain zero `unsafe` blocks. The functions call `RecipeApplicator::apply()` through
safe `RegisterAccess` trait — no unsafe needed.
Files: `nvpmu/src/init.rs`.

### D-HARDCODED-DRI-DEVICE — RESOLVED S203j
**Crate**: `nvpmu` | **Audit**: hardcoding evolution
Hardcoded `/dev/dri/card0` in 3 init functions evolved to `DEFAULT_DRI_DEVICE` constant.
Documents future: accept device path as parameter for multi-GPU support.
Files: `nvpmu/src/init.rs`.

### D-ENV-RAW-STRINGS — RESOLVED S203j
**Scope**: `primal_sockets` | **Audit**: hardcoding evolution
30+ raw env var string literals in `SocketPathEnv::from_env()` evolved to interned
constants in `socket_env::*`. Added `TOADSTOOL_TARPC_SOCKET` and 25+ connection hint
constants (`TOADSTOOL_COORDINATION_ENDPOINT`, `LEGACY_SONGBIRD_URL`, etc.).
Files: `interned_strings/socket_env.rs`, `primal_sockets/env.rs`.

### D-DEPRECATED-STUBS — RESOLVED S203j
**Scope**: `runtime/gpu`, `runtime/universal`, `distributed`
Deprecated CUDA/OpenCL production stubs marked with `#[deprecated(since = "0.1.0")]`:
`CudaBackend`, `OpenClBackend`, `OpenClComputeUnit`, unified memory `OpenClBackend`,
OpenCL detection helpers. Compile-time deprecation replaces runtime-only error returns.
Files: `cuda_impl/mod.rs`, `opencl_impl/mod.rs`, `unified_memory/backends/opencl.rs`,
`universal/backends/opencl.rs`, `distributed/universal/detection/gpu.rs`.

### D-PLATFORM-PATHS-CONSTANTS — RESOLVED S203j
**Scope**: Workspace | **Audit**: hardcoding evolution
Created `constants::platform_paths` module with organized constants for procfs
(`CPUINFO`, `MEMINFO`, `LOADAVG`, cgroup paths), devfs (`KVM`, `DRI_DIR`,
`VFIO_CONTAINER`), sysfs (`BUS_PCI_DEVICES`), etc paths (`OS_RELEASE`,
`TOADSTOOL_DIR`, `RESOLV_CONF`), install paths (`OPT_TOADSTOOL`). Helper functions
for dynamic `/proc/{pid}/` paths. ~20 call sites across 10 crates evolved.
Files: new `constants/platform_paths.rs`, + ~15 production files.

### D-HARDCODED-PRIMAL-NAMES-S203J — RESOLVED S203j
**Scope**: Workspace | **Audit**: capability-based evolution
Remaining hardcoded `"toadstool"` string literals in production code evolved to
`PRIMAL_NAME` constant: `policies/types.rs`, `secret_string.rs`, `platform_paths/paths.rs`,
`display/ipc/client/discovery.rs`, `integration/primals/primal_types.rs`, `config/lib.rs`.
Files: 6 production files.

### D-WORKSPACE-DEPS — RESOLVED S203j
**Scope**: Workspace manifests
Unified inline dependency versions to `workspace = true` across all workspace member
crates. `tokio`, `serde`, `serde_json`, `async-trait`, `thiserror`, `tracing`,
`tracing-subscriber`, `uuid`, `futures`, `regex` — all consolidated. Extra features
preserved where needed (e.g. `serde = { workspace = true, features = ["rc"] }`).
Files: ~20 `Cargo.toml` files.

### D-MAGIC-NUMBERS — RESOLVED S203j
**Scope**: Workspace | **Audit**: hardcoding evolution
Magic numbers evolved to named constants: discovery fallback ports (`DEFAULT_COORDINATION_PORT`,
`DEFAULT_SECURITY_PORT`, `DEFAULT_STORAGE_PORT`), BYOB config (`RESOURCE_MONITORING_INTERVAL_SECS`,
`HEALTH_CHECK_INTERVAL_SECS`, `DEPLOYMENT_TIMEOUT_SECS`, named web port constants),
policy defaults (`POLICY_CACHE_TTL_HOURS`, `DEFAULT_MAX_COMPOSITION_DEPTH`,
`POLICY_VALIDATION_TIMEOUT_MS`).
Files: `primal_discovery_complete/mod.rs`, `byob/config.rs`, `policies/types.rs`,
`discovery_ports.rs`, `defaults/ports.rs`.

### D-TARPC-CLIENT-SOCKET — RESOLVED S203j
**Crate**: `client` | **Audit**: primalSpring downstream (socket unification)
`ToadStoolTarpcClient::discover()` resolved to the JSON-RPC socket (`compute.sock`)
instead of the tarpc socket (`compute.tarpc.sock`). Client connections to the wrong
socket got binary/JSON protocol mismatch errors.
**Fix**: Added `resolve_toadstool_tarpc_socket` to `primal_sockets` (mirrors server's
`tarpc_socket_filename_for_family` convention), interned `TOADSTOOL_TARPC_SOCKET` env
var, and wired `discover()` to `get_toadstool_tarpc_socket_path()`. +3 unit tests.
Files: `primal_sockets/paths.rs`, `primal_sockets/env.rs`, `primal_sockets/api.rs`,
`primal_sockets/mod.rs`, `interned_strings/socket_env.rs`, `client/tarpc_client.rs`.

## S203 Resolved Debt (Deep Audit & Evolution Execution)

### D-LARGE-FILE-REFACTOR-S203I — RESOLVED S203i
**Scope**: 52 production files across 22 crates
Massive test extraction sprint: inline `#[cfg(test)] mod tests { ... }` blocks extracted to
companion `*_tests.rs` files. ~10,000+ lines of test code moved out of production modules.
Production file count over 500 lines reduced from 38 to 25 (remaining files are pure production
code — hardware drivers, type definitions, crypto managers — with no extractable test blocks).

### D-HARDCODING-CORALREEF-NOTES-S203I — RESOLVED S203i
**Scope**: `server/dispatch/submit.rs`, `server/dispatch/shader_dispatch.rs`
Dispatch error metadata replaced hardcoded `CORALREEF_URL` / `CORALREEF_SOCKET` env var names
with capability-neutral guidance. Also: `discovery_defaults.rs` literal `"localhost"` replaced
with `DEFAULT_HOSTNAME` constant.

### D-LARGE-FILE-REFACTOR-S203G — RESOLVED S203g
**Scope**: 12 files across 8 crates
Smart test extraction from production files >540 LOC. Same pattern as S203c/S203e.
Companion `*_tests.rs` files with `#[cfg(test)] mod *_tests;` or `#[path]` declarations.
Files: builders, as400, cpu, rpc, service_discovery, software_hsm, client, crypto,
client_evolved, distribution, service, npu_dispatch.

### D-DEPRECATED-REMOVAL-S203G — RESOLVED S203g
**Scope**: 5 crates (config, common, client)
Removed 6 deprecated items with zero external callers:
`localhost_endpoint`, `METRICS_PORT`, `capability_typical_provider` (+ entire module),
`get_primal_default_port` (both wrappers), `resolve_legacy_primal_default_port`,
`TarpcClient::address()`.

### D-ASYNC-BLOCKING-GPU-DISCOVERY — RESOLVED S203g
**Scope**: `server/resource_validator/system_query.rs`
`discover_gpus_via_wgpu` was blocking the async executor with `std::thread::sleep` in a
poll loop. Evolved to `tokio::sync::oneshot` channel + `tokio::time::timeout` — fully
async-native, no executor blocking.

### D-FORWARD-CLONE-OPTIMIZATION — RESOLVED S203g
**Scope**: `server/pure_jsonrpc/handler/dispatch/forward.rs`
`dispatch_forward` cloned the entire JSON request when `params` key was absent.
Replaced with empty `serde_json::Map` fallback — avoids deep-cloning large payloads.

### D-NETWORK-HARDCODING-CENTRALIZATION — RESOLVED S203e
**Scope**: `auto_config`, `core/toadstool/byob`, `core/config`
Hardcoded network ranges (RFC1918 scan ranges, gateway fallback, subnet
defaults, host scan suffixes, TEST-NET-3 prefix) centralized to 8 named
constants in `core/config/defaults/network.rs`. Three call sites updated.
Files: `ecosystem_network.rs`, `byob/config.rs`, `byob/network_manager.rs`.

### D-LARGE-FILE-REFACTOR-S203E — RESOLVED S203e
**Scope**: 5 files across 4 crates
Smart test extraction from production files >550 LOC:
- `byob/byob_types.rs` (585→~280)
- `cross_spring_provenance.rs` (581→~420)
- `gpu_job_queue.rs` (581→~430)
- `handler/silicon.rs` (575→~390)
- `primal_capabilities/registry.rs` (581→~375)

### D-LD04-BTSP-AUTODETECT — RESOLVED S203d
**Crate**: `server` | **Audit**: LD-04 (primalSpring downstream — partial blocker)
BTSP-enabled sockets rejected plain JSON-RPC: primalSpring's `CompositionContext`
sends newline-delimited JSON-RPC and got `Broken pipe` on BTSP-framed sockets.
**Fix**: `handle_btsp_connection` now auto-detects protocol via first-byte inspection.
Binary (< 0x09) → BTSP handshake. Text (>= 0x09) → graceful fallback to NDJSON/HTTP.
`PrependByte<S>` adapter re-injects the consumed byte for the BTSP path.
+7 tests covering both code paths.
Files: `connection/unix.rs`, `connection/tests.rs`.

### D-ENV-DEPENDENT-TESTS — RESOLVED S203d
**Scope**: 2 tests across 2 crates
`test_connect_refused` (port 19999) and `verify_service_localhost_unbound_returns_false`
(port 65535) assumed specific ports were unbound — fragile in CI and shared environments.
Replaced with ephemeral bind-then-drop pattern for guaranteed free port.
Files: `ipc/platform/tcp.rs`, `cli/tests/discovery_coverage_tests.rs`.

### D-LARGE-FILE-REFACTOR-S203C — RESOLVED S203c
**Scope**: 10 files across 8 crates
Smart refactoring: extracted inline `#[cfg(test)] mod tests` blocks from production
files >500 LOC into separate `*_tests.rs` files. Files refactored:
- `cli/daemon/jsonrpc_server.rs` (638→391)
- `runtime/edge/lib.rs` (636→404)
- `security/policies/types.rs` (604→407)
- `runtime/gpu/cpu_resource.rs` (596→511)
- `nvpmu/power_manager.rs` (595→483)
- `management/performance/implementation/mod.rs` (594→194)
- `runtime/gpu/distributed/mod.rs` (590→417)
- `server/handler/transport.rs` (588→308)
- `distributed/cloud/scheduling.rs` (588→409)
- `client/lib.rs` (586→140)

### D-OPENCL-DETECTION-STUBS — RESOLVED S203c
**Crate**: `distributed` | File: `universal/detection/gpu.rs`
Four internal OpenCL detection stubs (`check_opencl_support`, `get_opencl_version`,
`get_opencl_device_type`, `get_opencl_compute_units`) marked `#[deprecated]` with
migration note. Associated tests removed (no deprecated API exercising in CI).

### D-UDS-SINGLE-SHOT — RESOLVED S203b
**Crate**: `server` | **Audit**: LD-04 (primalSpring downstream)
HTTP mode in `pure_jsonrpc/connection/unix.rs` and `tcp.rs` was single-shot:
processed one request, wrote `Connection: close`, and returned. Multi-step
dispatch sequences (submit → status → result) got broken pipe on second call.
**Fix**: Evolved to HTTP/1.1 keep-alive loop — server reads subsequent HTTP
requests on the same connection until client sends `Connection: close` or EOF.
NDJSON mode also fixed: empty lines between requests now skipped (previously
broke the connection). +7 tests covering keep-alive and NDJSON persistence.
Files: `connection/unix.rs`, `connection/tcp.rs`, `connection/tests.rs`.

### D-SOCKET-NAMESPACE-COLLISION — RESOLVED S203b
**Crate**: `server` | **Audit**: LD-05 (primalSpring downstream)
JSON-RPC and tarpc servers both bound the same `compute.sock` — tarpc's
`serve_unix` removed JSON-RPC's socket file and re-bound, orphaning the
JSON-RPC listener. Clients connecting to `compute.sock` would reach the
tarpc binary framing, not JSON-RPC.
**Fix**: Separated socket paths: JSON-RPC primary on `compute.sock`,
tarpc secondary on `compute.tarpc.sock`. New `tarpc_socket_filename_for_family`
helper generates family-scoped tarpc socket names. Cleanup at shutdown handles
both sockets. This also resolves the barraCuda namespace conflict: toadStool
claims `compute.sock` / `compute.tarpc.sock`, leaving `compute-math.sock`
available for barraCuda.
Files: `unibin/mod.rs`, `unibin/format.rs`.

### D-RUSTIX-DISPLAY-038 — RESOLVED S203
**Crate**: `runtime/display` | **Dep**: `rustix 0.38` → `1.1`
V4L2 ioctl wrappers migrated from `ReadOpcode`/`WriteOpcode`/`ReadWriteOpcode` +
`Getter`/`Updater`/`Setter` to rustix 1.x `ioctl::opcode::{read,write,read_write}`
const functions via type-concrete macros (`v4l2_getter!`, `v4l2_updater!`, `v4l2_setter!`).
Eliminates duplicate `rustix` majors from the dependency tree. Unused features
(`mm`, `process`, `io_uring`) dropped; only `fs` + `all-apis` remain.
Files: `Cargo.toml`, `v4l2/ioctl.rs`.

### D-CLIPPY-WARNINGS — RESOLVED S203
Four clippy warnings eliminated by evolving dead code into production use:
- `DispatchStatus::Running` wired in `submit.rs` (set before dispatch)
- `PipelineStageRequest.substrate` wired through to `PipelineStageResult` (visible in responses)
- `PipelineStatus::Failed` wired for graph validation failures (tracked pipelines)
- Redundant closure in `wire_l3.rs` replaced with method reference

### D-DOC-EMPTY-CODEBLOCK — RESOLVED S203
Empty Rust code block in `cli/src/ecosystem/services/mod.rs` changed from
`rust,ignore` to `text` (commented-out legacy code is not valid Rust).

### D-NVPMU-STALE-ALLOWS — RESOLVED S203
Stale `#[allow(unsafe_code)]` removed from `bar0` and `init` modules in `nvpmu`
(neither contains `unsafe` blocks — they use safe `hw-safe` wrappers).

### D-MMIO-ALIGNMENT — EVOLVED S203
`volatile_mmio.rs` alignment checks evolved from `debug_assert!` to release-mode
`MmioError::Misaligned` error returns. Prevents potential UB from misaligned
volatile reads/writes in release builds.

### D-FUZZ-CI — RESOLVED S203
Fuzz smoke job added to `.github/workflows/ci.yml`: three targets
(`fuzz_jsonrpc_parse`, `fuzz_config_toml`, `fuzz_btsp_framing`) run with
`-max_total_time=120` on nightly via `cargo-fuzz`. Matrix strategy with
`fail-fast: false`.

### D-BYOB-HARDCODED — RESOLVED S203
BYOB config hardcoded ports and timeouts extracted to named constants
(`DEFAULT_MAX_CONCURRENT_DEPLOYMENTS`, `COMMON_WEB_SERVICE_PORTS`, etc.).
Coordinator port now dynamically appended rather than statically positioned.

### D-DISPATCH-RESPONSE-SHAPE — RESOLVED S203
**Scope**: `server/dispatch/` (all handlers) | **Blocking**: Composition Elevation
primalSpring's typed extractors (`extract_rpc_result<T>` / `extract_rpc_dispatch<T>`)
required a consistent envelope across all dispatch variants. Previously:
- `shader.dispatch` responses used `"domain": "shader.dispatch"` and omitted `"operation"`
- Pipeline responses used `"domain": "compute.dispatch.pipeline"` with flat `stage_results`
- Status fields embedded error details in compound strings (`"failed: msg"`)
- `result` was sometimes present, sometimes absent, sometimes null

All 8 dispatch operations now share a single canonical envelope:
`{ domain, operation, job_id, status, output, error, metadata }`.
Status field is always a clean enum value (`submitted|running|completed|failed|partial_failure`).
Error details moved to dedicated `error` field. Type-specific context in `metadata`.
Wire contract documented in `specs/DISPATCH_WIRE_CONTRACT.md`.
Completes Node Atomic chain: coralReef → toadStool → barraCuda composition parity.

### D-DISPATCH-STATUS-COMPOUND — RESOLVED S203
**Crate**: `server/dispatch/types.rs`
`DispatchStatus::Display` and `PipelineStatus::Display` produced compound strings
(`"failed: msg"`, `"running:stage_id"`) that leaked internal state into the wire
`status` field. Added `as_str()` methods returning clean wire-stable enum tags.
`Display` impl preserved for debug/logging use.

### D-LARGE-FILE-REFACTOR — RESOLVED S203
**Scope**: Workspace (6 production files >550 LOC)
Smart test extraction from oversized `mod.rs` / `lib.rs` files:
- `server/src/background/mod.rs` 608→72 lines (tests → `tests.rs`)
- `distributed/src/cloud/federation/mod.rs` 594→109 (tests → `tests.rs`)
- `core/toadstool/src/encryption/provider.rs` 568→257 (tests → `provider_tests.rs`)
- `runtime/universal/src/runtime.rs` 576→249 (tests → `runtime_tests.rs`, `RuntimeStats` → `stats.rs`)

### D-PRIMAL-PORT-DEPRECATION — RESOLVED S203
**Crate**: `core/config/src/config_utils/network.rs`
`get_primal_default_port` (maps legacy primal names to capability ports) deprecated
with migration path. All callers migrated to `resolve_capability_port` directly
with capability identifiers (`COORDINATION`, `SECURITY`, `STORAGE`, `PLATFORM`).

### D-DISCOVERY-PORT-CENTRALIZATION — RESOLVED S203
**Scope**: `core/common`, `core/config`, `runtime/display`
Scattered fallback port definitions (`DISCOVERY_HTTP_PORT_FALLBACK` 8080,
`TOADSTOOL_DISCOVERY_FALLBACK_PORT` 9080, `DISPLAY_IPC_FALLBACK_PORT` 8091)
centralized into `common/constants/discovery_ports.rs` with re-exports via
`config/defaults/ports.rs`.

### D-CLIPPY-SUPPRESSIONS — RESOLVED S203
Resolved rather than suppressed:
- `server/resource_estimator/estimator.rs`: `unused_self` → converted helpers to
  associated functions
- `core/toadstool/biomeos_integration/auth/mod.rs`: `cast_sign_loss`/`cast_possible_wrap`
  → eliminated `as` casts with direct `u64` from `Duration::as_secs()`
- `runtime/gpu/buffer/access.rs`: `needless_pass_by_ref_mut` → documented as
  soundness requirement (exclusive borrow prevents aliased mutable GPU access)

### D-UNSAFE-BUFFER-EVOLUTION — RESOLVED S203
**Crate**: `runtime/gpu/src/unified_memory/buffer/access.rs`
`from_raw_parts`/`from_raw_parts_mut` evolved to `NonNull::slice_from_raw_parts`
(safe metadata construction) + `unsafe { .as_ref()/.as_mut() }` (aliasing contract
only). Safety documentation updated to match the narrower invariant.

### D-DENY-TOML-STALE-ADVISORIES — RESOLVED S203
**Scope**: `deny.toml`
Six stale RUSTSEC ignores removed (advisories no longer in dependency graph):
RUSTSEC-2024-0387, RUSTSEC-2024-0438, RUSTSEC-2025-0046, RUSTSEC-2025-0118,
RUSTSEC-2026-0020, RUSTSEC-2026-0021. Only RUSTSEC-2024-0436 (paste via
statrs→nalgebra→simba chain, INFO-level unmaintained) remains with updated reason.

## S202 Resolved Debt (Deep Debt Execution: Capability-Based Evolution)

### D-HARDCODED-PRIMAL-LITERALS — RESOLVED S202
Production `"toadstool"` string literals in `self_identity.rs`, `security_client/client.rs`,
and `identity.rs` now use the `PRIMAL_NAME` constant from `toadstool_common::constants`.
`"coral_reef_available"` JSON-RPC key evolved to `"shader_compiler_available"`.

### D-PRIMAL-NAME-DOCS — RESOLVED S202
~15 production doc comments referencing primal names (BearDog, NestGate, Songbird,
Squirrel) evolved to capability-based wording. Serde aliases and legacy mapping
tables retained for backward compatibility.

### D-SERIALPORT-DEFAULT — RESOLVED S202
`serialport` in `toadstool-runtime-specialty` made optional behind `serial-transport`
feature. Default builds no longer pull C/libudev transitive dependencies.

### D-DEAD-BARRACUDA-ALIAS — RESOLVED S202
`proxy_to_barracuda` dead code alias removed from `nautilus_handlers.rs`.

### D-JSONRPC-PARSE-DRY — RESOLVED S202
Triplicated parse-error response pattern in `jsonrpc_server.rs` (Unix, TCP, BTSP)
extracted into `dispatch_or_parse_error()` helper.

## S201 Resolved Debt (primalSpring Gap Closure & Coverage Push)

### D-PRIMALSPRING-GAP-PIPELINE — CONFIRMED RESOLVED S199
primalSpring April 11 audit listed "Pipeline scheduling for ordered dispatch (Open)"
and "Multi-stage pipeline ordering is still caller-side composition." This was stale:
`compute.dispatch.pipeline.submit` was implemented in S199 with full DAG-based
topological ordering, `previous_results` forwarding, and the exact tokenize→attention→FFN
pattern neuralSpring needs. The audit's own conclusion confirms: "All springs should
use stable compute.dispatch.pipeline.submit (S199) for multi-stage workloads."

### D-COVERAGE-PUSH-S201 — +46 tests
Wire L3 structural validation (14), dispatch types Display/serde/equality (12),
security hardening submodule tests: rate_limiter (6), intrusion detection (7),
input_validator (13), audit logger (7). All pure-logic, no hardware required.
Files: `wire_l3.rs`, `dispatch/types.rs`, `rate_limiter.rs`, `intrusion.rs`,
`input_validator.rs`, `audit.rs`.

## S200 Resolved Debt (Deep Debt Cleanup & Modernization)

### D-SERVICE-DISCOVERY-SIZE — RESOLVED S200
**Crate**: `core/common` | **File**: `service_discovery/service.rs`
File at 755 lines combined discovery + fallback logic. Extracted `fallback.rs` (186 lines)
for socket/TCP fallback resolution. `service.rs` reduced to 552 lines with cleaner
separation of concerns. `DiscoveredService::discovered_now()` and `.with_metadata()`
eliminate ~120 lines of repetitive construction boilerplate across all callers.

### D-RUSTIX-CLI-038 — RESOLVED S200
**Crate**: `cli` | **Dep**: `rustix 0.38` (dev-dependency)
Upgraded to rustix 1.1. `Signal::Int` → `Signal::INT`, `Signal::Term` → `Signal::TERM`.
All test code updated and passing.

### D-DEEP-AUDIT — RESOLVED S200
Full debt audit confirmed:
- 0 production unwraps (all `.unwrap()` in `#[cfg(test)]` or `#[test]`)
- 0 production mocks (all `MockProvider`/`MockPrimal`/`InMemoryAuthBackend` behind `#[cfg(test)]` or `#[cfg(any(test, feature = "test-mocks"))]`)
- 0 user-visible hardcoded primal names in production
- All hardcoded IPs/ports are self-configuration constants or test data
- ~66 unsafe blocks, all in hardware containment (hw-safe, nvpmu, akida-driver, display) with SAFETY comments
- 3 justified `#[expect(clippy::expect_used)]` in production (compile-time constant parse, catastrophic thread pool failure, assertion-guarded NonNull)

## S199 Resolved Debt (Pipeline Dispatch, primalSpring Upstream Gaps)

### D-PIPELINE-DISPATCH — RESOLVED S199
**Crate**: `server` | **Feature**: `compute.dispatch.pipeline.*`
primalSpring upstream gap: neuralSpring (PG-05) needed ordered multi-stage dispatch
(tokenize → attention → FFN) for ML inference over IPC. Implemented
`compute.dispatch.pipeline.submit` and `compute.dispatch.pipeline.status` JSON-RPC
methods. DAG-based topological execution with per-stage result forwarding via
`previous_results`. Wire L3 cost estimates, semantic mappings, and capability
advertisement added. 16 new tests (unit + integration). Resolves both:
- **PG-05 (Medium)**: Stable `compute.dispatch.submit` / `compute.execute` IPC
- **neuralSpring pipeline scheduling (Low)**: Ordered multi-stage dispatch hints
Files: `dispatch/pipeline.rs`, `dispatch/types.rs`, `dispatch/mod.rs`,
`handler/mod.rs`, `wire_l3.rs`, `mappings_core.rs`, `capabilities.rs`.

## S198 Resolved Debt (TS-01 visualization, BTSP Phase 2 UDS, health triad)

### D-GAP-TS01-VISUALIZATION — RESOLVED S198
**TS-01** closed for `crates/server/src/visualization_client.rs`: coralReef / shader-compiler discovery is unified on `capability.discover` (same direction as D-GAP-TS01-CAPABILITY-DISCOVERY S172-3 for `coral_reef_client.rs`). Removed `CORALREEF_SOCKET` / `CORALREEF_URL`, `coralreef-core.json` manifest, and coralreef directory scan.

### D-BTSP-PHASE2 — RESOLVED S198
BTSP handshake is enforced on **all** Unix-domain-socket accept paths: `tarpc_server.rs`, `daemon/jsonrpc_server.rs` (pure JSON-RPC main server already required BTSP).

### D-GAP-HEALTH-TRIAD — RESOLVED S198
Canonical shapes: `health.liveness` → `{"status":"alive"}`; `health.readiness` → `{"status":"ready","version":...}`; `health.check` → full health envelope (details per handler).


## S197 Resolved Debt (Transport Wiring, Fuzz Infra, Clippy, Dep Audit)

### D-TARPC-PHASE3 — RESOLVED S197 (Phase 3b → S203q)
Wired `TRpcTransport::send_message` in `integration/protocols/transport.rs`.
Transport resolves the target primal's Unix socket via capability-based
discovery (`get_socket_path_for_capability`) and forwards via JSON-RPC 2.0
(`UnixJsonRpcClient`), the universal protocol per wateringHole.
Phase 3b (binary tarpc framing) resolved S203q — see D-TARPC-PHASE3-BINARY.

### D-FUZZ-TARGETS-INIT — RESOLVED S197
Created `fuzz/` directory with `cargo-fuzz` / `libfuzzer` infrastructure:
- `fuzz_jsonrpc_parse`: JSON-RPC 2.0 request deserialization
- `fuzz_config_toml`: ToadStool TOML config deser + `validate()`
- `fuzz_btsp_framing`: BTSP length-prefixed frame decode via async `Cursor`
Workspace `Cargo.toml` excludes `fuzz/` from workspace members.

### D-CLIPPY-SERVER-BLANKET — RESOLVED S197
Server crate `#![allow(clippy::...)]` reduced from 34 suppressed lints to 5
(doc_markdown, doc_comment_double_space_linebreaks, similar_names,
struct_field_names, module_name_repetitions). All 51 warnings fixed:
`#[must_use]` on builders, `let...else`, `unused_async`, `unused_self`,
`items_after_statements`, `manual_let_else`, `unreadable_literal`,
`unnecessary_debug_formatting`, `unnecessary_wraps`, `ref_option`.
Similar cleanup applied to `auto_config` and `protocols` crates.

### D-DEP-AUDIT — RESOLVED S197
Audited all workspace dependencies for non–pure-Rust surface. No `ring`,
`openssl-sys`, `libc` (direct), or `sqlite` in production deps. All crypto
uses pure Rust crates (ed25519-dalek, x25519-dalek, chacha20poly1305, sha2).
Remaining native surface is hardware-facing (wgpu, drm, serialport, rustix)
and properly feature-gated. `ocl`/`cl-sys` legacy OpenCL stack noted for
future monitoring.

## S197 Earlier Resolved (Unsafe Tightening, VFIO Dedup, Legacy Names, Deps)

### D-UNSAFE-UNIFIEDMEMORY — RESOLVED S197
Tightened `from_raw_parts(_mut)` safety in `unified_memory/buffer/access.rs`:
- Removed dead `align_of::<u8>()` check (u8 alignment is always 1)
- Rewrote safety documentation with tabular invariant-enforcement mapping
  that accurately distinguishes runtime-checked vs backend-contract-assumed
- Documented what `validate_cpu_ptr` proves (allocation handle alive, NULL-page
  guard, non-zero size) vs what it assumes (backend maps `size` bytes, pointer
  remains mapped until `free_unified`)
Files: `runtime/gpu/src/unified_memory/buffer/access.rs`.

### D-VFIO-DEDUP — RESOLVED S197
Merged duplicate VFIO ioctl scaffolding:
- Exported `VFIO_TYPE` and `VFIO_BASE` from `hw-safe::vfio_dma` as public constants
- `nvpmu/src/vfio.rs` now imports from `hw-safe` instead of redeclaring
- Removed deprecated `dma_map_fd`/`dma_unmap_fd` (zero callers outside definition)
Files: `hw-safe/src/vfio_dma.rs`, `nvpmu/src/vfio.rs`.

### D-BTSP-EXPECT-EVOLVE — RESOLVED S197
Evolved BTSP handshake `expect("HMAC accepts any key size")` on both client and
server to fallible `map_err(|e| HandshakeError::KeyDerivation(...))`. Replaced
`unwrap_or_default()` in `send_handshake_error` with compile-time fallback bytes.
Files: `common/src/btsp/client.rs`, `common/src/btsp/server.rs`.

### D-LEGACY-NAME-CENTRALIZE — RESOLVED S197
Evolved inline string literals `"beardog"`, `"songbird"`, `"nestgate"`, `"squirrel"`
in production code to use centralized `interned_strings::primals::LEGACY_*_LABEL`
constants. Key files: `cli/src/templates/capability_helpers.rs` (6 map insertions),
`integration/primals/src/primal_types.rs` (4 match arms).

### D-CUDARC-DEPRECATE — RESOLVED S197
Removed `cudarc` C-FFI dependency from `runtime/gpu`. CUDA dispatch is now
handled by **barraCuda** (PTX, cuDNN, single-GPU) and **coralReef** (multi-GPU)
via capability-based IPC — ToadStool discovers CUDA capability at runtime
through the ecosystem mesh rather than embedding the NVIDIA toolchain.
- Removed `cudarc = "0.19"` dependency and 5 source files (~33 KiB)
- Replaced `cuda_impl/` with a deprecated stub pointing to barraCuda/coralReef
- `cuda` feature flag retained as empty no-op for backward compat
- `ai-ml` and `all-backends` features no longer pull CUDA
- Removed `cudarc` from `deny.toml` skip-tree
- Removed `FrameworkHandle::Cuda` variant from `types.rs`
- Resolves **D-CUDARC-FEATURE-GATE** — `--all-features` builds no longer
  require nvcc/CUDA toolkit
Files: `runtime/gpu/Cargo.toml`, `runtime/gpu/src/backends/cuda_impl/*`,
`runtime/gpu/src/types.rs`, `deny.toml`.

### D-WORKSPACE-DEPS-RECONCILE — RESOLVED S197
Reconciled workspace dependency declarations for `regex`, `config`, and `hex`:
- `regex`: `auto_config`, `runtime/specialty`, `security/policies` → `{ workspace = true }`
- `config`: `distributed`, `management/analytics` → `{ workspace = true }`
- `hex`: `cli`, `runtime/wasm`, `security/policies`, `neuromorphic/akida-models` → `{ workspace = true }`
Eliminated version drift risk (inline versions `"1.0"` vs workspace `"1.10"`).

## S196 Resolved Debt (Socket Naming, BTSP Handshake, Framing, Family ID)

### D-SOCKET-DOMAIN-NAMING — RESOLVED S196
Evolved socket naming from primal-based (`toadstool.sock`) to domain-based
(`compute.sock` / `compute-{fid}.sock`) per `PRIMAL_SELF_KNOWLEDGE_STANDARD.md`
v1.1. Legacy symlink `toadstool.sock → compute.sock` maintained during migration.
Removed separate `.jsonrpc.sock` socket — unified to single domain-named socket.
Updated `identity.get` to report `socket_name: "compute.sock"`.
Files: `server/src/unibin/format.rs`, `server/src/unibin/mod.rs`,
`common/src/constants/primal_identity.rs`, `common/src/primal_sockets/paths.rs`,
`common/src/platform_paths/paths.rs`, `client/src/client/core.rs`,
`core/toadstool/src/ipc/platform/{mod,unix}.rs`, showcase examples.

### D-BTSP-HANDSHAKE — RESOLVED S196
Implemented full BTSP handshake per `BTSP_PROTOCOL_STANDARD.md` v1.0.0:
- Client: `BtspClient::handshake()` (ephemeral X25519, HKDF-SHA256,
  HMAC-SHA256 challenge-response)
- Server: `BtspServer::accept_handshake()` (verification + session keys)
- Pure Rust crypto stack: `x25519-dalek`, `hkdf`, `hmac`, `sha2`,
  `chacha20poly1305` — no C FFI (ecoBin compliant)
- Feature-gated behind `btsp` (default on)
- Full round-trip test: handshake succeeds with matching seed, rejects
  with wrong seed, directional key agreement verified
Files: `common/src/btsp/{mod,types,client,server,framing}.rs`,
`common/Cargo.toml`, workspace `Cargo.toml`.

### D-BTSP-FRAMING — RESOLVED S196
Implemented length-prefixed BTSP frame codec (4-byte BE u32, max 16 MiB) per
`BTSP_PROTOCOL_STANDARD.md`. Server connection handler detects BTSP mode
(`is_btsp_required()`) and switches between NDJSON (dev) and length-prefixed
framing (production). `BtspFrameReader`/`BtspFrameWriter` types for typed access.
Files: `common/src/btsp/framing.rs`, `server/src/pure_jsonrpc/connection/unix.rs`.

### D-FAMILY-ID-PRECEDENCE — RESOLVED S196
Fixed `SocketPathEnv::from_env()` to read `TOADSTOOL_FAMILY_ID` first per
`PRIMAL_SELF_KNOWLEDGE_STANDARD.md` v1.1 (`{PRIMAL}_FAMILY_ID → FAMILY_ID`).
Previous order was `BIOMEOS_FAMILY_ID → TOADSTOOL_FAMILY`; now
`TOADSTOOL_FAMILY_ID → TOADSTOOL_FAMILY → BIOMEOS_FAMILY_ID`.
Files: `common/src/primal_sockets/env.rs`.

## S195 Resolved Debt (Standards Compliance, NDJSON, Logging, Benchmarks)

### D-SCYBORG-LICENSE — RESOLVED S195
Added `LICENSE-ORC` (Open Research Commons) and `LICENSE-CC-BY-SA` (Creative Commons
Attribution-ShareAlike 4.0) to complete the scyBorg triple license per
`wateringHole/LICENSING_AND_COPYLEFT.md`. AGPL-3.0 was already present as `LICENSE`.

### D-TARPC-SERVER-GATE — RESOLVED S195
Feature-gated `tarpc` on server crate per wateringHole `PRIMAL_IPC_PROTOCOL.md`
(tarpc OPTIONAL, JSON-RPC REQUIRED). `tarpc`, `tokio-util`, `tokio-serde` now
optional behind `tarpc` feature (default=on for backward compat). Modules
`tarpc_server`, `rpc_types`, `coordinator_executor` gated with `#[cfg(feature = "tarpc")]`.
Files: `server/Cargo.toml`, `server/src/lib.rs`.

### D-NDJSON-SESSION — RESOLVED S195
Evolved `pure_jsonrpc` server Unix+TCP handlers from single-shot to persistent
NDJSON sessions per `PRIMAL_IPC_PROTOCOL.md`. Connections now loop: read line →
process → write response + newline → read next line until EOF. HTTP path remains
single request-response. Backward compatible with existing single-request clients.
Files: `connection/unix.rs`, `connection/tcp.rs`.

### D-LOGGING-INCONSISTENCY — RESOLVED S195
Evolved `security/sandbox/{macos,windows}.rs` from `log::` to `tracing::` macros
(structured fields). Aligns all crates on `tracing` as the single logging facade.
Files: `sandbox/src/macos.rs`, `sandbox/src/windows.rs`.

### D-WATCHDOG-UNWRAP — RESOLVED S195
Replaced `.lock().unwrap()` in `nvpmu/watchdog.rs` production thread with graceful
mutex-poisoning handling. Watchdog exits loop on poison; `stop()` skips notify on
poison. No more panic risk from std::sync::Mutex poisoning.
Files: `nvpmu/src/watchdog.rs`.

### D-CI-SKIP-MISMATCH — RESOLVED S195
Fixed CI coverage step `--skip performance` (overly broad) to match local script:
`--skip performance_bench --skip slow`. Prevents skipping `testing::performance`
module coverage (~360 lines).
Files: `.github/workflows/ci.yml`.

### D-TOOLCHAIN-FILE — RESOLVED S195
Added `rust-toolchain.toml` pinning stable channel with `rustfmt`, `clippy`,
`llvm-tools-preview` components and musl cross-compile targets.

### D-BENCHMARKS — RESOLVED S195
Created Criterion benchmark infrastructure. `server/benches/jsonrpc_throughput.rs`
benchmarks `process_request` for `capabilities.list`, `health.liveness`, `identity.get`.
`process_request` promoted to pub for bench access.
Files: `server/benches/jsonrpc_throughput.rs`, `server/Cargo.toml`.

## S192-194 Resolved Debt (BTSP Guard, Headless GPU, Capability Field Evolution)

### D-CAPABILITY-FIELDS — RESOLVED S194
Remaining struct fields using primal names evolved to capability-based: `nestgate_integration` → `storage_integration` (with `#[serde(alias)]`), `NestGateMount` → `StorageMount` in production return types. Doc comments cleaned across tarpc_client, CLI banner, auth types, storage types, orchestration discovery, visualization client. Primal-named test functions renamed. ~400 intentional legacy-compat refs remain (env fallbacks, serde aliases, parse_type match arms).

### D-HEADLESS-GPU — RESOLVED S193
GPU discovery crash isolation: `discover_gpus_via_wgpu()` runs in `std::thread::spawn` with `catch_unwind` and 5-second timeout. `select_backends()` restricts to `Backends::VULKAN` when `TOADSTOOL_HEADLESS=1`. `gpu_guards::is_headless()` for test gating. Prevents SIGSEGV from NVIDIA proprietary driver interaction in headless environments.

### D-BTSP-FIELD-NAMES — RESOLVED S193
BTSP field renames: `beardog_required` → `security_required`, `nestgate_integration` → `storage_integration` in `BiomeSecurity` with `#[serde(alias)]` backward compatibility.

### D-GAP-MATRIX-12 — RESOLVED S192
`validate_insecure_guard()` at server startup refuses when both `FAMILY_ID` + `BIOMEOS_INSECURE=1` are set. `is_btsp_required()` returns true when `FAMILY_ID` is set. BTSP client awareness logging at startup. +11 tests.

## S189-191 Resolved Debt (Wire Standard L3, Documentation, Debris)

### D-WIRE-L3-COST — RESOLVED S191
Wire Standard L3 `cost_estimates` and `operation_dependencies` added to `capabilities.list`. 55+ methods with per-method cost model (cpu, gpu_eligible, latency_ms, energy, memory_pressure). Energy/time/compute model — not monetary. 20+ operation dependency chains.

### D-USER-VISIBLE-PRIMAL-NAMES — RESOLVED S191
Last 4 user-visible hardcoded primal names removed from CLI strings (cli_root banner, dispatch manifest, universal adapter errors). Zero user-facing primal names remain.

### D-WIRE-L2 — RESOLVED S190
Wire Standard L2 compliance: `health.liveness` returns `"status": "alive"`, `capabilities.list` returns wire envelope, `identity.get` returns `domain` and `license`.

### D-GAP-MATRIX-05 — RESOLVED S189
Server mode documented: `SERVER_METHODS.md` rewritten (67 methods, 11 namespaces), `DAEMON_MODE_USER_GUIDE.md` updated with correct CLI commands and socket verification.

### D-STALE-DEBRIS — RESOLVED S189/S191
Removed `examples/biome-production.yaml` (392L), root `biome.yaml` (96L) — both unreferenced, stale primal names, non-UDS health checks. Fixed broken doc links, stale changelog claims, un-ignored sys-crate test.

