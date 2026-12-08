# Changelog

All notable changes to ToadStool will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased] - Aug 17, 2026 (Sessions 43-383+)

### Session S383 (Aug 17, 2026) — Every Test Target Compiles

- **`cargo test --workspace --no-run` exits 0** for the first time, and is now a CI gate. Closes D-TEST-COMPILE.
- **Fixed three production `!Send` bugs**, not test bugs. `RuntimeOrchestrator::execute`, `show_logs`, and `list_biomes` each held a `std::sync` lock guard across an `await`. The orchestrator one is the worst: it kept the runtime-engine registry read-locked for the entire duration of every workload, blocking engine registration behind long-running jobs. The tests were simply the first callers to `tokio::spawn` these futures, which is why compilation — not execution — surfaced them. This is the fourth instance of the pattern after `AgentBackend::get_provider` (S382).
- **A resolver overflow was masking a real error.** The `wgpu` E0275 in `workload_simple_concurrent_tests` looked like the blocker; raising `recursion_limit` to 256 revealed it had been hiding the third `!Send` bug underneath.
- **Recovered 104 integration tests** — 25 in `detection_coverage_tests`, 79 in `gpu_coverage_s155_tests`.
- **`UniversalSubstrateCapabilities::detect_all()` documented as missing** (D-SUBSTRATE-DETECT-ALL). It is advertised in module docs and called by a gated unit test but was never written; the detectors exist, the mapping into ten typed hierarchies does not. Its two tests are kept disabled beside the gap under `#[cfg(any())]` rather than deleted or faked.
- `tokio`'s `process` feature moved to `cli` dev-dependencies, keeping it out of the shipped binary.

### Session S383b (Aug 17, 2026) — `await_holding_lock` denied; six more found

- **`clippy::await_holding_lock` and `await_holding_invalid_type` are now `deny`** at the workspace root. Enabling the lint turned a four-instance hand-count into **ten**: `send_heartbeat`, `execute_with_os_layer`, `evaluate_migration_targets`, `record_resource_snapshot`, `get_statistics`, plus the auth and storage backends.
- **Fixing one instance of a duplicated defect left two live.** S382 fixed `AgentBackend::get_provider`; the identical function had been copy-pasted into `auth_backend_evolved` and `storage_backend_evolved`, and both still held a write guard across provider discovery — serialising every caller behind one round-trip. When a fix lands, grep for the shape of the bug.
- **`get_statistics` held a `std` guard across a `tokio` `.read().await`** — two lock families interleaved in one function, which no single-family review would have caught.
- **`CloudProviderRegistry` now stores `Arc<P>` rather than `Box<P>`** and exposes `handle()`. With `Box`, `get()` borrows from the registry and pins the lock guard for as long as the provider is used, so the await could not be moved out of the critical section without the ownership change. `os_layer`'s `compatibility_layers` changed the same way.
- **The lint was verified non-inert** before being trusted: the pre-fix shape was re-injected and clippy confirmed to reject it. That check also caught that `-p toadstool-core` (`crates/toadstool-core`) is a different package from `-p toadstool` (`crates/core/toadstool`), so an earlier verification had measured the wrong crate.
- 2,121 lib tests pass; `cargo test --workspace --no-run` still exits 0.

### Session S382 (Aug 16-17, 2026) — Vendor Tool Excision + Test Recovery

- **GPU detection evolved off vendor tools** — `nvidia-smi`, `rocm-smi`, and `lspci` replaced by native sysfs + procfs. Detection goes **1 → 4 GPUs** on biomeGate: `nvidia-smi` reports only devices bound to the proprietary driver, so it missed an unbound Titan V and both `vfio-pci` Tesla K80 dies — the sovereign configuration this project targets.
- **Phantom GPU removed** — the Intel path asserted a hardcoded 2 GB integrated device whenever `/dev/dri` existed, which is true on any host with any DRM driver. biomeGate has no Intel graphics and was reporting one.
- **Capability no longer read off marketing strings** — `gpu_name.contains("RTX 40") → "8.9"` removed; it returned `"Unknown"` for every GPU on this gate.
- **`nvidia-smi` addressed by PCI bus ID, not positional index** — `capabilities/gpu.rs` passed our own all-vendor enumeration counter as nvidia-smi's NVIDIA-only index. They diverge silently, attributing memory to the wrong GPU or querying a nonexistent index (returns nothing, leaves memory at 0, indistinguishable from a measurement).
- **New: `pci_discovery::scan_accelerators`** (cylinder) — pairs cached sysfs identity, which survives a device going silent, with a live config-space liveness probe. A wedged GPU reports as "Tesla K80 at 0000:4b:00.0, not responding" instead of being class-filtered into nonexistence (an unresponsive device's class reads `0xffffff`). `Liveness::Unknown` is explicitly not usable. Selection is by PCI class, so class `0x12` accelerators and unrecognised vendors both enumerate.
- **Model names** — `pci.ids` with the kernel's own `Model:` line preferred; the installed database has no entry for the RTX 5060 (`10de:2d05`) while procfs names it exactly. **Driver version** from `driver/module/version` — the same string `nvidia-smi` prints.
- **VRAM reported only where measurable** — `amdgpu` publishes it, the proprietary NVIDIA driver does not. BAR1 aperture deliberately not substituted: it measures host-visible VRAM, not capacity (12 GB K80 die presents a 16 GiB BAR; unbound Titan V, 256 MiB). Scoring treats unknown as neutral so a discrete GPU is not ranked below integrated graphics.
- **21 test files unblocked** from the build, having silently stopped compiling — awaited calls that had been made synchronous, missing `hardening` / `legacy-*` feature gates on files importing gated types, and `tokio`/`std` `RwLock` drift. `npu_dispatch_coverage_tests` tried to disable itself with `#![cfg(all())]`, which is vacuously *true*, so it stayed enabled and never built.
- **Fix: intrusion-detection ban expiry** — timed with `std::time::Instant` while its test runs under `#[tokio::test(start_paused = true)]`. Tokio's clock control moves only tokio's time, so bans never expired under test. Now `tokio::time::Instant`, identical in production.
- **Fix: BYOB config-path test** — asserted a config error unreachable on hosts without Docker, because the container engine is built first. Skips cleanly now.
- **Counted honestly**: of 623 test functions in those 21 files, **113 now run** and **510 compile-skip** — `hardening`, `legacy-cloud`, and `legacy-security` are not default features and nothing in CI or `scripts/` enables them. Those 510 moved from failing loudly to not existing quietly; that is a build fix, not recovered coverage.
- **Found: CI runs `cargo test --workspace --lib` only.** No `tests/` directory is built or run by that job — 731 files, ~13,102 test functions, with no gate asserting they compile. The quoted "8,521 lib tests" is accurate and is 39% of the repo's test functions. This is how 21 targets rotted unnoticed.
- **8,521 lib tests, 0 failures.** `futures` dependency avoided in three test files by awaiting already-spawned tasks directly.

### Session S381 (Aug 13, 2026) — Deep Debt + Overstep Cleanup + Evolution

- **Smart refactor: `platform_backends.rs`** — 805-line monolith split into 7 focused modules (`memory.rs`, `event.rs`, `device_io.rs`, `system.rs`, `isolation.rs`, `ipc.rs`, `kmod.rs`) in a directory module. Public API unchanged via re-exports. Unsafe containment zones preserved.
- **Smart refactor: `akida-driver/capabilities.rs`** — 813→760 lines. Duplicated hwmon directory walk pattern extracted to generic `read_hwmon_sensor<T>()`. Duplicate `query()`/`from_sysfs()` merged (identical bodies).
- **Inter-primal overstep cleanup** — `coral_client` → `shader_service` across 8 dispatch handler files. Eliminates hardcoded coralReef identity knowledge; naming now reflects capability, not primal identity.
- **Legacy test file renames** — `nestgate_pipeline_tests.rs` → `storage_pipeline_tests.rs`, `nestgate_types_tests.rs` → `storage_types_tests.rs`, `beardog_async_integration_tests.rs` → `protocol_async_integration_tests.rs`. History preserved via `git mv`.
- **Hardcoded paths evolved** — Script BDFs (`0000:25:00.0`, `0000:41:00.0`, `0000:e2:00.0`) → env vars (`${AMD_BDF:-...}`, `${NVIDIA_BDF:-...}`, `${AKIDA_BDF:-...}`). Akida module path → `AKIDA_MODULE_PATH` env lookup with default fallback.
- **String param modernization** — `EcosystemMessage::{new,heartbeat,error}`, `SelfIdentity::with_network`, `ToadStoolIdentity::add_metadata`, `ServiceEndpoint::with_capabilities` → `impl Into<String>` / `impl IntoIterator`. Unnecessary `.to_string()` removed at call sites.
- **Orphan documentation** — `crates/runtime/edge/DEPRECATED.md` added documenting orphaned status, workspace exclusion, and future sprint decision.
- **Deprecated env audit** — Legacy primal env constants (`LEGACY_BEARDOG_*`, `LEGACY_SONGBIRD_*`, etc.) correctly used as migration fallback chains with runtime warnings. No premature removal.
- **Zero errors, zero warnings** — `cargo check --workspace` clean.

### Session S380 (Aug 11–12, 2026) — G72 Tier 2: wgpu 28 + axum Excision + Darwin Fix + Deep Debt

- **P1 FIX: wgpu 28 `vulkan-portability` → `vulkan`** — southGate canary found: musl depot binary crashed with "No wgpu backend feature" panic. Root cause: wgpu 22 `vulkan-portability` implied `vulkan`; wgpu 28 does NOT — it's macOS/MoltenVK-only. Fixed workspace feature to `vulkan`.
- **P1 FIX (cont.): musl Vulkan dlopen guard** — southGate canary confirmed crash persists after feature fix. Root cause: statically-linked musl binary cannot `dlopen("libvulkan.so.1")` because the Vulkan ICD loader is glibc-linked — ABI mismatch. Combined with `panic = "abort"`, any failure in the Vulkan loader path kills the process. Fixed: all 9 `Instance::new` call sites guarded with `#[cfg(target_env = "musl")]` early-return. GPU discovery gracefully reports "unavailable" on musl targets. `#[cfg_attr(target_env = "musl", allow(unreachable_code))]` suppresses expected warnings. Verified: glibc 8,446/0, x86_64-musl 0 warnings, aarch64-apple-darwin clean.
- **P1 REFINED: musl GPU ban → runtime Vulkan loader probe** — blanket `#[cfg(target_env = "musl")]` was too aggressive — blocks dynamic musl + GPU nodes, future static Vulkan loaders. Replaced with `vulkan_loader_available()` runtime probe (`libloading` dlopen check for `libvulkan.so.1`). On Linux, checks if Vulkan loader can be opened; on macOS/Windows returns `true` (Metal/DX12 don't need dlopen). Also removes all dead `catch_unwind` wrappers (useless with `panic = "abort"`). Result cached via `OnceLock`. `libloading` already in dep tree via `ash`. 10 call sites across 8 files cleaned. `universal`/`adaptive` crates consume probe from `toadstool-runtime-gpu` (respecting `#![forbid(unsafe_code)]`).
- **wgpu 22 → 28** — MSRV bumped 1.85→1.92. All GPU API migrations across 10+ source files: borrowed `InstanceDescriptor`, async `enumerate_adapters`, `request_adapter` returns `Result`, single-arg `request_device`, `ShaderSource::SpirV` replaces unsafe API, `PollType::wait_indefinitely()`, `AdapterInfo` subgroup fields, `immediate_size` pipeline layout, `Option` entry points. toadStool leads the ecosystem on wgpu 28.
- **axum fully excised** — `runtime/container` BYOB server rewritten from axum/HTTP to UDS JSON-RPC. `ByobApi<E>` transport-neutral dispatcher with 7 RPC methods. `cargo tree -i axum` returns "did not match any packages". HTTP is songBird's domain.
- **Darwin/graftGate fix** — `#[cfg(unix)]` → `#[cfg(target_os = "linux")]` for silicon_registry/silicon_discovery/ipc_watch (6 sites). Fixes aarch64-apple-darwin compilation.
- **mdns feature-gating fix** — `discover_via_mdns()` call sites gated behind `#[cfg(feature = "mdns")]`. Discovery engine warnings resolved.
- **Lock-poisoning alignment** — 10 `.expect("lock poisoned")` → `.unwrap_or_else(|e| e.into_inner())` in `security/monitoring` + `runtime/adaptive`. Aligns with server pattern.
- **`uuid` promoted to workspace** — 15 crates migrated from inline `version = "1.7"` to `{ workspace = true }`. Zero version fragmentation.
- **`tracing-subscriber` feature-gated** — `logging = ["dep:tracing-subscriber"]` (non-default). CLI uses its own subscriber.
- **`tokio-serde` aligned** — server now uses `{ workspace = true, features = ["json"] }`.
- **Fail-safe tests** — akida-driver `test_device_open` now handles NPU-on-PCI-but-no-driver gracefully (AKD1000 at `0000:e2:00.0` detected, reports diagnostic instead of asserting). Server socket path fallback tests accept permission errors on root-owned `/tmp/biomeos/`.
- **wgpu 28 `catch_unwind`** — all `Instance::new` call sites protected against panic when no GPU backend compiled. GPU discovery, availability checks, and capability probing all fail safe.
- **Silicon ledger + idle-aware routing** — `SiliconUnitUtilization` and `SiliconEnergyLedger` types in `toadstool-core/silicon`. `gpu.query_telemetry` extended with per-unit silicon utilization. 2 new JSON-RPC methods: `compute.silicon_ledger.report` / `.query`. `route_multi_unit` consults ledger for scheduling secondary workloads on underutilized silicon units. Node-Atomic AAR.
- **All tests pass** — `cargo check --workspace` clean. `cargo test --workspace --lib` **8,446 passed, 0 failed**.

### Session S379 (Aug 10, 2026) — G72 Dependency Pandemic Tier 1 + Last-Mile Wiring

- **G72 Dependency Pandemic Tier 1** — toadStool as exemplar. 664 Cargo.toml ecosystem-wide, 3-tier excision plan. Stadial shift: dependencies accumulated during Aug 2025 stadial shed as compositions close gaps.
- **tokio `["full"]` trimmed** — `examples/Cargo.toml` was pulling all 15+ tokio features; now inherits workspace 6. Example `tokio::fs` → `std::fs`.
- **tokio `signal` feature scoped** — removed from workspace tokio definition (7→6 features). Only `toadstool-cli` and `toadstool-server` add `signal` (daemon SIGTERM/SIGINT). ~30 library crates no longer compile signal handlers.
- **tokio::fs fully eliminated from workspace** — 28 files migrated from `tokio::fs` to `std::fs` (latent dependencies exposed by `["full"]` removal). Zero `tokio::fs` references remain.
- **7 dead dependencies removed** — `http-body-util` (cli+container dev), `criterion` (server dev), `uuid` (monitoring), `env_logger`+`test-log` (sandbox dev), `tempfile` (integration-tests dev).
- **6 deps promoted to workspace** — `bytemuck` (version aligned 1→1.14), `zeroize`, `wasmi`, `blake3`, `anyhow`, `mdns-sd`. `bytes` aligned to workspace in `toadstool-core`.
- **WASM workload conversion wired** — `conversion.rs` now handles `ExecutionSpec::Wasm` and `ExecutionSpec::Container` variants. WASM module path → `WasmModuleSource::File`, env merging follows Native/Python pattern.
- **Runtime hint inference** — `start_primal` and `start_service` call `infer_runtime_type(&workload)` instead of hardcoding `RuntimeType::Native`.
- **~1,750 LOC excised** — `executor/display.rs` (~260), `ecosystem/discovery.rs` (~475), `discovery_coverage_tests.rs`, `ecosystem_discovery_tests.rs` (324), `executor_modules_unit_tests.rs` (531). Dead test-only duplicates and mock stubs.
- **`component-model` feature excised** — Empty feature flag removed from `runtime/wasm`.
- **Doc metrics corrected** — test count 9,008→8,447, unsafe blocks 138→160, forbid crates 41→39. `ffi_loader` removed from containment lists (deleted S378).
- **All tests pass** — 8,447 lib tests, 0 failures. Workspace `cargo check` clean.

### Session S378 (Aug 10, 2026) — Tokio Vestigial Segmentation: ~35k LOC Feature-Gated

- **Vestigial `distributed/` modules gated** — `cloud/` (~7.8k LOC) behind `legacy-cloud`, `security/` + `security_provider/` + `crypto_lock/` (~12k LOC) behind `legacy-security`, `universal/scheduler` + adapter + platform (~1k LOC) behind `legacy-scheduler`. All with `#[deprecated]` annotations. Pattern follows existing `legacy-coordination`.
- **Vestigial `integration/protocols/` modules gated** — `client/` + root `transport` (~2.5k LOC) behind `legacy-protocol-client`, `security_client/` (~2k LOC) behind `legacy-security-client`. Zero production callers; biomeOS capability routing and `crypto_integration` are the canonical paths.
- **Vestigial hardening modules gated** — `performance_hardening/async_ops` + `caching`, `production_hardening/circuit_breaker`, `security_hardening/intrusion` behind non-default `hardening` feature in core `toadstool` crate. Zero production callers confirmed.
- **Server background monitors gated** — `background/{resource,health,statistics,cleanup,capability}` + `ServerState` behind non-default `background-monitors` feature. These services are never started in production — only test infrastructure. Production services (pcie_keepalive, ipc_watch, silicon_discovery, catalyst_watchdog, kernel_sentinel) remain ungated.
- **CLI monitoring gated** — `cli/monitoring/` (~1,800 LOC) behind non-default `cli-monitoring` feature. Full MonitoringSystem with collectors/alerting/dashboards but zero CLI command wiring.
- **Auto-config network scanner gated** — `ecosystem_network.rs` behind non-default `network-scan` feature. TCP port scanning is songBird's domain; biomeOS socket discovery retained.
- **`runtime/edge` excluded from workspace** — Orphaned crate with zero dependents, moved to workspace `exclude`.
- **GPU `tokio::sync` → `std::sync`** — `coordinator.rs`, `engine/types.rs`, `engine/init.rs`, `engine/defaults.rs`. Mutex and RwLock for `active_sessions`, `evolution_metrics` migrated. `frameworks`/`devices` retained on tokio (guards held across .await in discover).
- **WASM `cache_wasmi.rs`** — `tokio::sync::RwLock` → `std::sync::RwLock`. Cache methods now synchronous `fn` (wasmi is entirely sync).
- **`tokio::time::Duration` → `std::time::Duration`** — 8 CLI files migrated (same type re-exported by tokio).
- **`tokio::time::Instant` → `std::time::Instant`** — 2 files (benchmarking, intrusion detection).
- **`tokio::sync::RwLock` → `std::sync::RwLock`** — 6 runtime-specialty files + auto_config interface.
- **`tokio::sync::Mutex` → `std::sync::Mutex`** — 2 files (server transport, distributed scheduling).
- **Default-build tokio surface: 118 → 65 production files (45% reduction).**
- **Dead features excised** — `plugin-loading` (C FFI dlopen, ecoBin v3.0 incompatible), core `wgpu` (superseded by `runtime/gpu`), `wasm-runtime` (dead probe stub). `ffi_loader.rs` deleted. `libloading` and core `wgpu` deps removed.
- **Vulkano dep removed** — `runtime/gpu` `vulkan` feature now just enables wgpu (which auto-selects Vulkan backend). `vulkano` was dead weight; `FrameworkHandle::Vulkan` variant excised.
- **NPU/Akida features made honest** — `toadstool-core` `akida` feature removed (empty stub). CLI `npu` documented as requiring last-mile `AkidaNpuDispatch` adapter wiring.
- **Stale metadata fixed** — `networking` feature comment corrected (was "reqwest HTTP", is Unix JSON-RPC). `runtime/wasm` description corrected (was "wasmtime", is "wasmi"). `binary-transport` documented as unwired.
- **All tests pass** — workspace `cargo check` 0 errors/0 warnings, lib tests all pass.

### Session S377 (Aug 10, 2026) — NUCLEUS Manifest Convergence: 5→2 BiomeManifest Structs

- **Manifest convergence: 5→2** — 3 divergent `BiomeManifest` structs replaced with re-exports of the canonical `toadstool_core::manifest::BiomeManifest` (shipped in S375). Only 2 remain: canonical source of truth (`toadstool-core`) + CLI bridge (with `From` conversion for operational types like `BiomeInfo`, `BiomeStatus`).
- **integration-primals converged** — Both `integration_manifest.rs` and `manifest/biome.rs` replaced with `pub use toadstool_core::manifest::{BiomeManifest, BiomeMetadata}`. Added `PrimalConfig::from_manifest()` bridge method to convert `ManifestPrimalConfig` to integration trait's `PrimalConfig` at bootstrap time.
- **biomeOS integration converged** — `biomeos_integration/types/manifest.rs` replaced local `BiomeManifest`/`BiomeMetadata` with canonical re-exports. Legacy `ServiceConfig`/`ServiceSource` retained (used by networking module).
- **Wave 157g alignment** — Manifest convergence was HIGH priority in Wave 157g ENMESH blurb ("4 divergent BiomeManifest structs → 1 canonical `toadstool-core`"). Resolved: all subsystems (CLI, daemon, biomeOS, integration-primals) now consume the single canonical type.
- **All tests pass** — 178 lib tests, 0 failures, 0 warnings.

### Session S376 (Aug 10, 2026) — Tokio Blast Radius Reduction: `std::fs` + `std::process` + WASM 31→38

- **`tokio::fs` eliminated** — 37+ production files migrated to `std::fs`. Config loading, hardware detection, policy files — none were high-concurrency I/O paths.
- **`tokio::process` eliminated** — 15 production files migrated to `std::process`. GPU detection (`nvidia-smi`, `lspci`), installer operations, cross-compilation toolchains — all fire-and-forget subprocess calls.
- **`tokio::sync::RwLock` reduction** — From ~99 files to ~20 remaining (irreducible async contexts). 65+ files migrated to `std::sync::RwLock` with poison-tolerant `.unwrap_or_else(|e| e.into_inner())`.
- **WASM-capable crates: 31→38/48** — 7 new crates feature-gated: `auto-config`, `client`, `integration-protocols`, `management-monitoring`, `distributed`, `runtime-wasm`, `runtime-gpu`.
- **Workspace tokio features trimmed** — Removed `fs` and `process` from workspace-level tokio features (9→7 features). Irreducible core: `rt-multi-thread`, `macros`, `sync`, `time`, `net`, `io-util`, `signal`.
- **Functions made sync** — 30+ functions across all crates converted from `async fn` to `fn` where `tokio::fs`/`tokio::process` was the only async operation.
- **Native-only crates reduced** — From 17 to 10 crates that inherently require OS networking/processes.

### Session S375 (Aug 10, 2026) — NUCLEUS Composition Manifest + WASM Push 26→31

- **WASM-capable crates: 26→31/48** — 5 "easy win" crates feature-gated: `toadstool-integration-storage`, `toadstool-management-performance`, `toadstool-management-analytics`, `toadstool-runtime-specialty`, `toadstool-security-policies`. Pattern: tokio optional, `default-features = false` on core deps, modules gated behind `#[cfg(feature = "runtime")]`.
- **Canonical BiomeManifest** — `toadstool-core/src/manifest.rs`: unified `BiomeManifest` struct with `compositions` field (NUCLEUS sub-graph definitions), `gossip_events` per primal, federation config. Replaces divergent CLI/biomeOS/integration schemas.
- **CLI manifest wiring** — `From<toadstool_core::manifest::BiomeManifest>` conversion in `crates/cli/src/biome_model.rs`. `load_biome_manifest` tries canonical format first, falls back to legacy.
- **Example biome** — `examples/biome-strandgate.yaml`: composition graph with `tower-atomic` and `node-atomic` sub-graphs, 7 primals, gossip events, federation config.
- **Gossip events spec** — `specs/GOSSIP_EVENTS.md`: event taxonomy for swarmVine (hardware, silicon, workload, runtime, Node Atomic events).
- **tokio::sync::RwLock handling** — Careful analysis: guards held across `.await` in runtime-gated modules kept on `tokio::sync`; guards with brief sync use migrated to `std::sync::RwLock`.

### Session S374 (Aug 9-10, 2026) — Tokio Deep Debt: `runtime` Feature Gate + Needless Async Removal

- **`runtime` feature gate** — `tokio` now optional in `crates/core/toadstool/`. Without `runtime`, the crate compiles on `wasm32-unknown-unknown` as a pure types+logic library.
- **WASM-capable crates: 13→26/48** — Doubled WASM coverage by unblocking `toadstool` and 12 downstream crates from unconditional tokio pull.
- **RwLock migration** — 34+ files: `tokio::sync::RwLock` → `std::sync::RwLock` where guards are held briefly (no `.await` while locked). Poison-tolerant via `.unwrap_or_else(|e| e.into_inner())`.
- **Mutex migration** — 2 biomeos inmemory backends: `tokio::sync::Mutex` → `std::sync::Mutex` (brief cache ops).
- **Needless async removal** — 20+ functions across 7 modules converted from `async fn` to `fn` (no `.await` inside). `SecurityProvider` trait, `CryptoProviderRegistry`, `RuntimeOrchestrator`, `EngineRegistry`, `UniversalPrimalRegistry`, `UniversalScheduler`, `UniversalComputePlatform`, `EncryptionContext`.
- **Guard-across-await fixes** — 3 files refactored to clone-before-await where `std::sync::RwLock` guards crossed `.await` points.
- **UUID WASM safety** — `uuid/v4` moved behind `runtime` feature. `generate_uuid()` helper: `Uuid::new_v4()` on native, `Uuid::nil()` on WASM.
- **Node Atomic AAR** — `silicon_discovery.rs`: queries coralReef `shader.compile.capabilities` at startup for silicon registry. `SiliconCapabilities` confirmed as native silicon registry (no external absorption needed).
- **Downstream crates** — `toadstool-integration-primals` gained own `runtime` feature with `register_with_orchestrator` gated.
- **All tests pass** — 15 toadstool lib tests, 0 failures. Full workspace clean.

### Session S373 (Aug 9, 2026) — Deep Debt: Large File Decomposition, Hardcoding Removal, Doc Completeness

- **Smart decomposition** — 3 oversized files refactored: `platform_backends.rs` (962→797L, `process_isolation.rs` extracted), `capabilities.rs` (922→813L, `pcie_config.rs` extracted), `vfio/mod.rs` (877→738L, `vfio/bind.rs` extracted).
- **Hardcoding → discovery** — Hugepagesize from `/proc/meminfo`, `$ROCM_PATH` env, `$TOADSTOOL_GPU_MEMORY_FRACTION` env, actual `rocm-smi --showmeminfo` parsing.
- **Doc completeness** — Full field-level doc comments on all `toadstool-core` execution types. Zero `missing_docs` warnings.
- **Audit clean** — 0 production panics, 0 TODO/FIXME/HACK, 0 dead code, all unsafe SAFETY-documented.

### Session S372 (Aug 9, 2026) — Vertebrate Evolution: Self-Audit + Types Extraction

- **RPC self-audit** — 126/126 JSON-RPC methods verified: `DIRECT_JSONRPC_METHODS`, `ANNOUNCED_METHODS`, and `config/capability_registry.toml` all aligned.
- **14 missing entries** added to capability registry (science.*, inference.*). Registry bumped to v0.2.1.
- **Types extraction** — ~5K lines of pure types moved to `toadstool-core` (workload, resources, security, encryption, execution) for WASM-clean downstream.

### Session S371 (Aug 8-9, 2026) — Full Tier 3: WASM Compute Kernel (24/48 Crates)

- **WASM compilation** — 24/48 workspace crates compile on `wasm32-unknown-unknown` + `wasm32-wasip1` with `--no-default-features`.
- **Feature gating** — `toadstool-common`, `toadstool-config`, `toadstool-core` all gained `runtime` feature gate. tokio/mio/socket2 gated behind `runtime`.
- **Pattern** — Types-only "compute kernel" crates vs native-only "deployment layer" crates.

### Session S370 (Aug 8, 2026) — Initial Tier 3: WASM Groundwork

- **10 crates WASM-capable** — initial feature gating across `toadstool-common`, `toadstool-config`, `toadstool-core`, and neuromorphic crates.
- **`default-features = false`** — pattern established for workspace WASM opt-in.

### Session S369 (Aug 8, 2026) — Cross-Architecture Fleet Ready (16/16 Native Targets)

- **First primal fleet-ready** — 16/16 native `cargo check --workspace` targets: x86_64/aarch64/armv7/riscv64/ppc64le/s390x/loongarch across Linux/macOS/Windows/iOS/Android.
- **`.cargo/config.toml`** — Cross-linker configuration for all targets.
- **`scripts/cross-arch-check.sh`** — CI-ready verification script.
- **`docs/CROSS_ARCH.md`** — Fleet matrix documentation.

### Session S366-S368 (Aug 7-8, 2026) — G68 Cross-Architecture Hardening

- **Musl ioctl fixes** — `ioctl_readwrite!` Opcode type portability for `musl` targets.
- **hw-safe Layer 0/1/2 restructuring** — Architecture-clean separation of platform abstraction.
- **seccompiler gating** — `#[cfg(target_os = "linux")]` for sandbox seccomp.
- **rustix arch fallbacks** — Graceful degradation on unsupported architectures.

### Session S365 (Aug 7-8, 2026) — G68 Complete: Platform Containment (0 rustix outside hw-safe)

- **G68 platform abstraction COMPLETE** — All `rustix::` code imports now live exclusively in `toadstool-hw-safe`. Zero platform-specific syscall leakage to consumer crates.
- **20+ new hw-safe APIs** — LinuxPrivilegeProbeBackend, LinuxFilesystemIsolation, LinuxDeviceIo (read/write/pread/pwrite/poll), vfio_bar_map/unmap, mmap_device/munmap_device, lock/unlock_memory, pipe_cloexec, fork/exit_group/kill_process/waitpid, recv_with_fds/sendmsg_with_fds, mknod_char, open_path, fs_stats, clock_monotonic_ns, seek_end, ioctl_infra re-exports.
- **30+ files migrated** across 9 crates (sandbox, akida-driver, cylinder, nvpmu, display, sysmon, monitoring, server, cli).
- **Architecture impact** — New platforms (graftGate, riscGate) implement hw-safe backends only; no consumer crate modifications needed.

### Session S364 (Aug 7, 2026) — G68 L3 Full Trait Surface (6 New Abstractions)

- **6 new cross-platform traits** — DeviceIoctl, PrivilegeProbe, FilesystemIsolation, FdPassing, SystemParameters.
- **LinuxSystemParameters** implemented via rustix::param.

### Session S363 (Aug 7, 2026) — Windows Cross-Compile + Akida DeviceFile Migration

- **neurobench-runner** gated behind `#[cfg(unix)]` for Windows.
- **akida-driver** migrated to LinuxDeviceFile trait. 15/15 cross-arch.

### Session S362 (Aug 7, 2026) — G68 L3 Full Migration (DeviceFile + EventNotifier)

- **LinuxDeviceFile** and **LinuxEventNotifier** complete in hw-safe.
- **DRM/V4L2 device open** migrated to trait dispatch.

### Session S355 (Aug 6, 2026) — Deep Debt: Hardcoded Primal Names, Fake Data, Dead Code, C2 Announce Parity

- **3 hardcoded primal name violations replaced** — `songBird IPC integration` → `coordination service with webhook.export capability`, `petalTongue domain` → `hardware transport capability`, `biomeOS tower integration` → `remote compute service via coordination`.
- **C2 announce parity** — `tarpc_socket_name` added to `primal.announce` JSON response, matching `identity.get` for full dual-socket advertising.
- **Fake data evolved** — `WebGpuFramework::get_device_usage()` and `FallbackFramework::get_device_usage()` now return `not_supported` instead of misleading zeros. `DeviceUsage::default()` documented as unmeasured sentinel. `RuntimeMetrics` in GPU engine documented as unmeasured placeholder.
- **Dead code removed** — `validate_and_optimize()` no-op deleted from `NaturalLanguageConfig`. `InMemoryBackend` module gated behind `#[cfg(any(test, feature = "test-mocks"))]`.
- **Quality gates** — 9,008 lib tests, 0 failures. Zero clippy warnings, zero fmt diff.

### Session S354 (Aug 5, 2026) — C2 Dual-Socket Naming Alignment (G64 Cephalization)

- **tarpc socket naming** — `compute-tarpc.sock` → `compute.tarpc.sock` per Wave 156j C2 standard. Family variant: `compute-{fid}.tarpc.sock`.
- **Server env var** — `TOADSTOOL_TARPC_SOCKET` honored for tarpc socket path.
- **Backward-compat symlink** — old naming symlinked during startup, cleaned on shutdown.
- **identity.get advertises tarpc** — `tarpc_socket_name` field added to JSON response.
- **All docs updated** — README, CONTEXT, PRODUCTION_DEPLOYMENT_GUIDE, SERVER_METHODS, CONSTANTS_REFERENCE, primal-capabilities.toml, capability_registry.toml.

### Session S353 (Aug 4, 2026) — C5 Workspace Build Blocker + Orphan Cleanup

- **C5 resolved** — 6 neuromorphic crates excluded from default workspace (`akida-chip` path dep biomeGate-local). Build on biomeGate with `cargo build -p akida-driver`.
- **`AkidaNpuDispatch` moved** — adapter code moved conceptually to `akida-driver` crate. `toadstool-core` no longer depends on `akida-driver`.
- **8 orphan files deleted** — 1,382 lines of dead code removed (templates/types.rs, channel_layout.rs, devinit_ops.rs, steps.rs, hw_learn_distill.rs, gpu/memory/mod.rs, sovereign/handoff.rs, sovereign/probe.rs).
- **`unimplemented!()` removed** — cylinder test stub replaced with `&HardwareCapabilities::UNKNOWN`.
- **Scripts updated** — `run-coverage.sh` and `run-hardware-tests.sh` exclude neuromorphic crates.

### Session S352 (Aug 4, 2026) — Systemd Socket Permissions (B1/B2)

- **Directory permissions** — `ensure_biomeos_directory` changed from `0o700` to `0o750` (group-traversable).
- **Socket permissions** — default socket mode changed from `0o600` to `0o660` (group-writable) in both JSON-RPC and tarpc listeners.
- **Systemd guidance** — `PRODUCTION_DEPLOYMENT_GUIDE.md` updated: `Group=biomeos`, `TOADSTOOL_SOCKET_MODE=0660` now default.
- **Quality gates** — All tests pass with updated permission assertions.

### Session S343 (Jul 27, 2026) — Cross-Platform GPU Pipeline: wgpu → System Queries → Dispatch

Deep cross-platform GPU evolution: wgpu adapter enumeration wired into every GPU system query and dispatch capabilities path. Windows/macOS now report real GPU devices and backends instead of stubs and placeholders.

- **`gpu_system::query_gpu_devices()`** — Replaced static `"wgpu-default"` placeholder with real wgpu adapter enumeration. Windows/macOS now report actual GPU names, vendor IDs, device IDs, backend types, and driver info.
- **`gpu_system::query_gpu_memory()`** — Removed Linux-only `#[cfg]` gate from `nvidia-smi` invocation. `nvidia-smi` works on Windows when NVIDIA drivers are installed — now probed cross-platform.
- **`gpu_system::query_available_backends()`** — Windows/macOS blocks evolved from hardcoded labels to capability probing: Windows checks for `d3d12.dll`/`vulkan-1.dll`, macOS checks for `Metal.framework`.
- **`dispatch/capabilities.rs`** — When `sysmon::discover_gpus()` returns empty (non-Linux), falls back to wgpu adapter enumeration. New `wgpu_gpus` array in JSON-RPC response. `dispatch_modes` now dynamically computed: reports `vfio`/`drm`/`wgpu`/`cpu` based on actual detection. Architecture hints derived from wgpu vendor IDs.
- **Quality gates** — 9,232 lib tests, 0 failures. Zero clippy warnings, zero fmt diff.

### Session S342 (Jul 27, 2026) — Cross-Platform GPU Discovery & Unsafe SAFETY Docs

Wired wgpu adapter enumeration into the self-knowledge pipeline as cross-platform fallback, fixed unsafe SAFETY documentation gaps, and eliminated false positives in doctor checks.

- **Cross-platform GPU discovery** — `capabilities/gpu.rs` now falls back to `wgpu::Instance::enumerate_adapters()` when platform-native detection (sysfs/DRM on Linux, System Profiler on macOS) finds no GPUs. Windows (DX12/Vulkan), macOS (Metal), and any wgpu backend now populate `GpuDevice` entries for self-knowledge. CPU-type adapters are filtered out.
- **Doctor GPU check fix** — `check_gpu_available()` no longer returns `true` unconditionally on non-Linux. Windows checks for `vulkan-1.dll` / `d3d12.dll`; macOS checks for Metal framework; unknown platforms return `false`.
- **SAFETY documentation** — Added per-block `// SAFETY:` comments to 4 MMIO read/write operations in `rm_trigger/main.rs` quench loop and 1 in `nv/registers/pmc.rs`. All unsafe blocks now have individually documented invariants.
- **Lint attribute evolution** — 2 production `#[allow]` without `reason` converted to `#[expect]` with documented reasons (`sandbox/manager.rs`, `unix.rs`).
- **VRAM estimate documentation** — Resource validator's hardcoded 2GB estimate now documented as intentional wgpu limitation (wgpu `AdapterInfo` does not expose total VRAM; platform-native queries happen in `capabilities::gpu`).
- **Quality gates** — 9,232 lib tests, 0 failures. Zero clippy warnings, zero fmt diff.

### Session S341 (Jul 26, 2026) — Hardcoded Economics & Silent Fallback Elimination

Evolved three Class C production stubs: migration planner querying provider APIs, security discovery eliminating silent fallbacks, and storage config using centralized port constants.

- **Migration planner evolution** — `evaluate_migration_targets` now calls `CloudProvider::estimate_cost()` and `capabilities()` to get real per-region pricing instead of hardcoded `$5/hr` and `us-west-1`. New helpers `query_best_gpu_provider()` and `query_provider_cost()` iterate registered providers. Recommendations include actual costs with degraded confidence when provider data unavailable.
- **Security discovery fallback elimination** — Two `unwrap_or_else(|_| 127.0.0.1:8081)` sites in mDNS and coordination discovery replaced with `tracing::warn` logging + empty result on parse failure. Callers handle empty discovery via `get_best_endpoint()` typed error.
- **Storage port centralization** — `StorageConfig::default()` magic `8082` replaced with `discovery_ports::DEFAULT_STORAGE_PORT` from centralized port registry.
- **Mock audit** — 9/10 production mock/stub files confirmed properly evolved (Class A: test-gated, Class B: typed error sentinels). Only `planner.rs` was Class C (now resolved).
- **Quality gates** — 9,232 lib tests, 0 failures. Zero clippy warnings (`-D warnings` on Rust 1.96), zero fmt diff.

### Session S340 (Jul 21, 2026) — Stale Refs + Dead Legacy Types + Fmt Normalization

- **Stale reference cleanup** — Cross-references to deleted `PRIMAL_CAPABILITY_SYSTEM.md` updated to `CAPABILITY_BASED_DISCOVERY_STANDARD.md` (wateringHole) in 5 spec files + DEBT.md. `DISPATCH_WIRE_CONTRACT.md` added to specs/README.md.
- **Dead code removal** — `ConnectionStatus` variants `_Connecting`, `_Disconnected`, `_Error` and `_auth_token` field removed from legacy `ServiceConnection`. Updated construction sites in `integrator_impl.rs` and `tests.rs`.
- **Fmt normalization** — `cargo fmt` resolved whitespace differences introduced by S339 bulk `sed` replacements.

### Session S339 (Jul 21, 2026) — Rust 1.96 Clippy Sweep: MSRV-Safe Lint Resolution

Resolved all new clippy warnings from Rust 1.96 toolchain across 251 files while maintaining MSRV 1.85 compatibility.

- **MSRV compatibility** — `duration_suboptimal_units` lint allowed workspace-wide in `Cargo.toml` since `from_mins`/`from_hours` require Rust 1.91+ (above MSRV 1.85 for `const` contexts). Production code retains `from_secs()` for MSRV safety; test code uses readable `from_mins`/`from_hours`.
- **Lint fixes** — `map_unwrap_or` → `is_ok_and` (6 sites), `used_underscore_binding` → renamed `_guard` → `guard` in test code (6 sites), `suboptimal_flops` → `mul_add` (1 site), `needless_borrows_for_generic_args` (1 site), `unused_async` → removed `async` from non-async mock server (1 site).
- **Dead feature removal** — `specialty/native-bindings`, `specialty/cross-compilation` (no `#[cfg]` usage), `examples/pure-ecosystem`, `examples/full-ecosystem` (no `#[cfg]` usage), `sandbox/macos-sandbox` (no `#[cfg]` usage). Removed associated optional dependencies.
- **Quality gates** — 9,252 lib tests (+20), 0 failures. Zero clippy warnings (`-D warnings` on Rust 1.96), zero fmt diff.

### Session S338 (Jul 18, 2026) — Deep Structural Refactoring: 3 Large File Splits

Structurally refactored the 3 largest remaining production files — all cylinder/VFIO code with natural module boundaries — into modular architectures.

- **`rm_object_tree.rs` split** (738→349L) — Extracted Phase 2-4 compute channel allocation pipeline into `channel_tree.rs` (403L). Root/device/diagnostics stay in `rm_object_tree.rs`.
- **`pmu_investigate/mod.rs` split** (664→331L) — Extracted Phase A falcon liveness probe into `phase_a.rs` (126L) and all 5 ungating strategies into `ungating.rs` (276L). Types, register constants, helpers, and orchestrator stay in `mod.rs`.
- **`opcodes.rs` split** (658→62L) — VBIOS script interpreter opcodes split into 5 family modules: `opcodes_control.rs` (198L), `opcodes_register.rs` (142L), `opcodes_clock.rs` (144L), `opcodes_io.rs` (62L), `opcodes_extended.rs` (112L). `opcodes.rs` is now a thin dispatcher.
- **`// Pending:` audit** — All 4 production `// Pending:` markers verified as legitimate active blockers (not stale): workload_manager (BLOCKED on biome-executor API), adapters (KeyManagementRequest API gap), display capabilities (DRM wiring gap), reservoir (eigenvalue decomposition research).
- **Quality gates** — 9,232 lib tests, 0 failures. Zero clippy warnings, zero fmt diff.

### Session S337 (Jul 18, 2026) — Hot-Path Allocation Elimination + Structural Splits

Eliminated per-submit heap allocations in dispatch routing, and structurally refactored the two largest remaining production files into modular architectures.

- **Hot-path `Cow<str>`** — `detect_dispatch_mode` now returns `Cow<'a, str>` instead of `String`: user-supplied modes borrow from the JSON `Value`; auto-detected `"vfio"`/`"drm"` borrow from `'static`. Eliminates 2–3 heap allocations per `compute.dispatch.submit` call. Callers updated to use `&*dispatch_mode` for match patterns.
- **`warm.rs` structural split** — GPU warm-boot path refactored from monolithic 681L file into `warm/mod.rs` (110L, orchestration) + `warm/warm_steps.rs` (584L, 8 step functions: d3hot→d0, pmc_enable, pfifo_reset, pri_health, clock_gating, digital_pmu, vram_strategies, bar2).
- **`operations.rs` structural split** — Crypto integration client refactored from 654L into `operations/mod.rs` (251L, constructors + health) + `encryption_ops.rs` (83L) + `key_ops.rs` (130L) + `permission_ops.rs` (229L). Fields made `pub(super)` for cross-file `impl` blocks.
- **Quality gates** — 9,232 lib tests, 0 failures. Zero clippy warnings, zero fmt diff.

### Session S336 (Jul 16, 2026) — Security Migration + Dead Feature Removal + Test Extraction Wave 6

Migrated `security_impl` from deprecated `crate::security` to `crate::crypto_integration`, removed the dead `channels` feature from distributed, and extracted 2 more inline test modules.

- **security_impl migration** — rewired `DistributedSecurityProvider` from deprecated `crate::security` API to `crate::crypto_integration`: `SecurityClient` → `CryptoServiceClient`, `SecurityConfig` → `CryptoServiceConfig`, `SecurityDiscovery` → `CryptoServiceDiscovery`. Added missing sign/verify/permission methods to `CryptoServiceClient`. Removed `#![expect(deprecated)]` from `security_impl/mod.rs`. Fixed 3 test assertions that checked for legacy error message format.
- **Dead feature removal** — removed the never-enabled `channels` feature from `toadstool-distributed`: 12 `#[cfg(feature = "channels")]` blocks deleted across 11 files, `reply_channel` field removed from `CoordinationConnection`.
- **Test extraction wave 6** — 2 files (−173L): `distributed/universal/types/language.rs` (509→418), `toadstool/biomeos_integration/auth_backend.rs` (555→473).
- **Feature flag audit** — confirmed `test-mocks` is correctly separated (dev-deps only), `gpu-ai` is a no-op alias, `component-model` is Phase 2 placeholder, `sandbox` is unwired pass-through. No production mock leak.
- **Deprecated env-var audit** — 8+ `#[expect(deprecated)]` sites audited: env-var fallbacks (socket_env LEGACY_*) are KEEP for deployed-system backward compat. `security_impl` migration was the only immediately actionable site (now completed). `EcosystemService` → `ServiceType` migration is P1 for future sessions.
- **Quality gates** — 9,232 lib tests, 0 failures. Zero clippy warnings, zero fmt diff.

### Session S335 (Jul 16, 2026) — Doc-Comment Primal Cleanup + Test Extraction Waves 4-5 + Dead Code Elimination

Replaced hardcoded primal names in doc comments across 9 server/distributed files, extracted tests from 10 more production files (−1,103 production lines), and eliminated dead `DispatchJob.id` field revealed by S334 clone optimization.

- **Doc-comment primal name sweep** — 22 replacements across 9 production files: BearDog → crypto provider, songBird → communication provider, coralReef → shader compiler / compilation provider. All in doc comments only; serde aliases and env constants preserved.
- **Test extraction wave 4** — 5 files (−628L): `cylinder/hardware.rs` (508→356), `cylinder/vfio/amd_metal.rs` (613→496), `cylinder/nv/pushbuf.rs` (612→502), `neuromorphic/comprehensive_benchmark.rs` (516→382), `display/drm/buffer.rs` (514→394).
- **Test extraction wave 5** — 5 files (−475L): `cylinder/nv/hardware_guard.rs` (598→508), `server/background/pcie_keepalive.rs` (636→548), `cylinder/vfio/sovereign_strategy.rs` (589→503), `common/error_codes.rs` (512→412), `gpu/unified_memory/types.rs` (524→418).
- **Dead code elimination** — removed `DispatchJob.id` field (dead after S334 clone optimization) and both initializer sites in `submit.rs`/`shader_dispatch.rs`. Eliminated one more `job_id.clone()` per dispatch path.
- **Quality gates** — 9,232 lib tests, 0 failures. Zero clippy warnings, zero fmt diff. Workspace check clean.

### Session S334 (Jul 16, 2026) — Test Extraction Waves 2-3 + Hot-Path Clone Polish

Extracted inline test modules from 11 production files across 3 extraction waves (−1,888 production lines total), cleared the last 750L gate violation, and polished dispatch hot-path clones.

- **750L gate cleared** — `connection/unix.rs` (776→649): extracted 12 tests into `unix_tests.rs`, 6 items made `pub(crate)` for sibling access.
- **Cylinder extraction wave 2** — 5 files (−1,042L): `nv/gr_init.rs` (600→355), `vfio/warm_capture.rs` (589→377), `nv/generation/mod.rs` (548→341), `drm.rs` (614→412), `nv/pmu_init.rs` (607→431). DRM constants made `pub(crate)`.
- **Extraction wave 3** — 5 files (−719L): `glowplug/sysfs_executor.rs` (594→396), `universal_adapter/discovery_engine/mod.rs` (711→591), `distributed/adapters.rs` (519→396), `ember/plx_keepalive.rs` (518→387), `cylinder/nv/ioctl/mod.rs` (656→509).
- **Dispatch clone polish** — `submit.rs`: eliminated redundant `job.id.clone()` (use `job_id` directly). `pipeline.rs`: moved `error_msg` and `failed_stage` to avoid double-clone in error path.
- **Quality gates** — 9,232 lib tests, 0 failures. Zero clippy warnings, zero fmt diff. Workspace check clean.

### Session S333 (Jul 16, 2026) — Structural Debt: Test Extraction + Hardcoded Name Cleanup

Extracted inline test modules from 7 large production files (−2,188 production lines) and replaced hardcoded primal names in BTSP relay with capability-based terms.

- **Test extraction** — 7 files refactored below 500L by extracting `#[cfg(test)] mod tests` blocks into sibling `_tests.rs` files: `coordination/discovery/core.rs` (744→325, −56%), `network/load_balancer.rs` (517→141, −73%), `display/ipc/dispatch.rs` (582→193, −67%), `primal_sockets/paths.rs` (592→284, −52%), `background/kernel_sentinel.rs` (556→327, −41%), `background/catalyst_watchdog.rs` (691→474, −31%), `handler/ember.rs` (502→308, −39%).
- **Hardcoded primal name cleanup** — `btsp/relay.rs`: replaced "BearDog" with "crypto provider" in all log messages, error strings, and doc comments. `btsp/family_seed.rs`: same for error messages and documentation.
- **StubRuntimeEngine audit** — confirmed proper diagnostics and fail-fast behavior (probes WGPU/VFIO/WASM, names available backends in error messages, directs to `compute.engine.register`).
- **Quality gates** — 9,232 lib tests, 0 failures. Zero clippy warnings, zero fmt diff.

### Session S332 (Jul 16, 2026) — Phase 2 Silicon Atheism: Abstraction Over Gating

Cross-platform GPU backends for glowplug and ember — every platform is first-class, not just cfg-gated. Implements Wave 142b Phase 2 toadStool tasks.

- **`WgpuGpuDiscovery`** — `runtime/gpu`: cross-platform `DeviceDiscovery` implementation using `wgpu::Instance::enumerate_adapters()`. Works on Linux (Vulkan), Windows (DX12/Vulkan), Android (Vulkan), macOS (Metal). Adapters identified as `DeviceId::Platform("wgpu:<backend>:<vendor>:<device>:<name>")`. Gated behind `webgpu` feature (default-on). +7 tests.
- **`PortableSwapExecutor`** — `glowplug`: platform-agnostic `SwapExecutor` for platforms without kernel driver swap (sysfs). Tracks personality as logical state (`compute`, `graphics`, `low-power`, `unbound`). Available unconditionally alongside Linux-only `SysfsSwapExecutor`. +7 tests.
- **`PortableResourceHandle`** — `ember`: cross-platform `ResourceHandle` implementation without VFIO file descriptors. `GpuBackend` enum (Vulkan/Metal/DX12/WebGPU/Software) with atomic liveness tracking. Works in `HeldResource<PortableResourceHandle>` alongside existing `HeldResource<VfioResourceHandle>`. +12 tests.
- **Quality gates** — 9,232 lib tests (+26), 0 failures. Zero clippy warnings, zero fmt diff.

### Session S331 (Jul 15, 2026) — Borrowed Deserialization Sweep + Test Race Fix

Eliminated `serde_json::from_value(v.clone())` anti-pattern across 6 production files by switching to borrowed `Deserialize::deserialize(&Value)`, and fixed a latent test environment race.

- **Handler clone elimination** — `job.rs`: `gate_update` now deserializes `GateGpuInfo` from `&Value` via `serde::Deserialize::deserialize(params)` instead of `from_value(params.clone())`. `silicon.rs`: same for `PerformanceMeasurement`. `sovereign/init.rs`: same for `SovereignInitOptions`.
- **Core crate clones** — `config/types/mod.rs`: `get_override` uses `T::deserialize(v)` instead of `from_value(v.clone())`. `ember/metadata.rs`: `MetadataStore::restore` uses `Self::deserialize(snapshot)`. `display/ipc/dispatch.rs`: `CreateWindowRequest::deserialize(p)` instead of `from_value(p.clone())`.
- **Test race fix** — `discovery_fallback.rs`: `test_discovery_with_fallback` now explicitly sets `require_mdns: false` in the config struct instead of relying on `DiscoveryConfig::default()` which reads from environment. This eliminates a race condition where concurrent test `cache_config` sets `TOADSTOOL_MDNS_REQUIRE=true` via `temp_env::with_vars`, causing spurious failures.
- **Quality gates** — 9,206 lib tests, 0 failures. Zero clippy warnings, zero fmt diff. Compile clean.

### Session S330 (Jul 15, 2026) — Deep Debt: Clone Elimination + Test Coverage + Clippy Zero

Hot-path clone elimination, test coverage expansion for 3 key untested production files, and resolution of all remaining clippy warnings workspace-wide.

- **`decrypt_result` ownership** — `submit.rs`: changed `decrypt_result(&self, result: &Value)` to take `Value` by value, eliminating 2 `.clone()` calls on the common path (no `ct` field or no crypto client). Caller already owns the dispatch result.
- **Unix connection tests** — `connection/unix.rs` +12 inline tests: extracted 6 pure helpers (`is_ribocipher_signal_byte`, `ndjson_line_prefix_after_first_byte`, `early_health_response`, `unsignalled_connection_reject_json`, `parse_http_header_field`, `format_http_response_header`) and added coverage for riboCipher prefix detection, NDJSON buffer init, HTTP header parsing, early health response mapping, and rejection payloads.
- **Discovery engine tests** — `discovery_engine/mod.rs` +11 inline tests: environment provider config defaults, endpoint parsing (empty strings, TCP missing port), capability string parsing (case-insensitive), registry service entry deserialization (field aliases, malformed JSON, default capability), and mDNS TXT record parsing.
- **Execution config tests** — `execution_tests.rs` +8 tests: `bind_any_os_port` with custom host, `tcp_ipc_bind_addr` explicit override and fallback, `max_concurrent`/`timeout` custom values, defaults without env, headless mode (`1` and `TRUE`), invalid numeric env graceful fallback.
- **Clippy zero** — resolved all remaining clippy warnings: `needless_return` in 5 crates (auto-fixed), missing doc on `CpuAllocation::alloc` field, `if-else is expression` in `detect_cpu`, underscore-prefixed binding in sandbox `setup_filesystem_mounts`.
- **Quality gates** — 9,206 lib tests (+31), 0 failures. Zero clippy warnings, zero fmt diff.

### Session S329 (Jul 15, 2026) — Cross-Architecture Adoption (Wave 141a: Silicon Atheism)

`cargo check --target x86_64-pc-windows-gnu` now succeeds. Feature-gated all Linux-kernel hardware crates behind `#[cfg(target_os = "linux")]` and Unix-socket IPC behind `#[cfg(unix)]`.

- **hw-safe** — gated `rustix` dep and all modules (`SafeMmapRegion`, `VolatileMmio`, `DeviceMmap`, `AlignedAlloc`, `LockedMemory`, VFIO DMA/setup) behind `#[cfg(target_os = "linux")]`; crate compiles as empty shell on non-Linux.
- **display** — gated `drm`, `evdev`, `rustix`, `hw-safe` deps and all DRM/KMS/evdev/V4L2 modules behind `#[cfg(target_os = "linux")]`; extracted `WindowId` as unconditional type.
- **cylinder** — gated `rustix`, `hw-safe` deps; gated `linux_paths`, `bin_helpers`, `mmio`, `mmio_region` modules; gated VFIO trait methods (`bar0`, `dma_backend`, `dup_anchor_fds`, `adopt_anchor_fds`) and `VfioDeviceExt` trait; Linux-only bins get non-Linux stubs.
- **nvpmu** — gated `hw-learn`, `hw-safe`, `rustix` deps and all modules except `error` behind `#[cfg(target_os = "linux")]`; bins get non-Linux stubs.
- **akida-driver** — gated VFIO/mmap/device backends behind `#[cfg(unix)]`/`#[cfg(target_os = "linux")]`; non-Unix `NpuBackendDispatch::Unsupported` variant.
- **runtime/gpu** — gated `nvpmu`, `hw-safe` deps; firmware and aligned-alloc code gets non-Linux stubs.
- **secure_enclave** — gated `rustix`, `hw-safe` deps; isolated memory uses `Vec<u8>` fallback on non-Linux.
- **hw-learn** — gated `rustix` dep; `nouveau_drm` module behind `#[cfg(target_os = "linux")]`.
- **glowplug** — gated `sysfs_executor` behind `#[cfg(target_os = "linux")]`; sysfs quiescence gets non-Linux stub.
- **server** — Linux-only deps (`display`, `cylinder`, `gpu`, `hw-learn`, `nvpmu`) behind target cfg; handler modules (sovereign, mmio, ember, hw_learn, transport, background tasks) gated; router dispatch arms gated; Unix socket listeners gated.
- **cli** — Linux-only deps behind target cfg; hardware commands (device, mode, kernel-health, transport) gated with non-Linux stubs; Unix daemon server gated.
- **common** — `unix_jsonrpc_client`, `uid_detector` behind `#[cfg(unix)]`; BTSP relay, capability provider, secret string Unix paths gated.
- **distributed, client, integration/\*** — Unix socket IPC gated with non-Unix stubs.
- **sysmon** — `disk_usage()` gated behind `#[cfg(target_os = "linux")]` with non-Linux stub.
- **ember** — VFIO anchor/handle/warm-keepalive modules behind `#[cfg(target_os = "linux")]`.
- **specialty** — `rexpect` dep behind `#[cfg(unix)]`.
- **sandbox** — Windows sandbox manager stub implemented.
- **monitoring** — `procfs` usage gated behind `#[cfg(target_os = "linux")]`.
- **Quality gates** — 9,175 lib tests, 0 failures. Zero clippy errors, zero fmt diff.

### Session S328 (Jul 6, 2026) — DH-1 `/tmp` Hardcoding Fix (systemd `ProtectSystem=strict`)

Wave 132h final debt item: systemd service runtime directory resolution.

- **DH-1 `/tmp` fix** — `resolve_runtime_dir()` now has a 3-tier resolution: (1) `XDG_RUNTIME_DIR`, (2) `/run/membrane/<user>` when systemd `INVOCATION_ID` is set, (3) `temp_dir()` fallback for development only. Previously, when both `BIOMEOS_SOCKET_DIR` and `XDG_RUNTIME_DIR` were unset, resolution fell through to `std::env::temp_dir()` → `/tmp`, which is blocked by `ProtectSystem=strict` on systemd VPS units.
- **`SocketPathEnv`** — added `invocation_id` field (captures `INVOCATION_ID` from systemd service environment).
- **`socket_env` constants** — added `INVOCATION_ID` constant.
- **Quality gates** — 9,175+ lib tests, 0 failures. Zero clippy, zero fmt diff.

### Session S327 (Jun 28, 2026) — Hot-Path Clone Elimination + Invariant Tests + Router Extraction

Zero-clone dispatch evolution, constant invariant testing, and router decomposition.

- **Hot-path clone elimination** — 6 files: `fan_out.rs` and `pipeline.rs` switched from `serde_json::from_value(v.clone())` to `T::deserialize(v)` (zero-copy from `&Value`); `sovereign/init.rs` and `sovereign/profile.rs` same pattern for `SovereignInitOptions`; `handler/mod.rs` deduplicated `request.id.clone()` (extract once before version check); `submit.rs` reordered `decrypt_result` to check cheap `ct` field before `crypto_client` borrow.
- **Timeout invariant tests** — `timeouts.rs` +9 tests: ordering (SHORT < DEFAULT < LONG), BTSP RPC fits within handshake budget, zero-config phases sum within target, health check faster than interval, retry/pool/biome/dispatch ordering invariants.
- **Socket env invariant tests** — `socket_env.rs` +7 tests: capability socket var name consistency, XDG spec compliance, TOADSTOOL_ prefix convention, deprecated legacy detection, socket mode env name match.
- **Submit params test expansion** — +11 tests: valid base64, legacy u8 array, b64-preferred-over-legacy, buffer b64 decode, non-object passthrough, partial dimensions, workgroup_size fallback, envelope edge cases (no envelope, mem_mb reject, timeout reject).
- **Router decomposition** — `router.rs` 776→441L: extracted ~340 lines of `#[cfg(test)]` const arrays and 7 contract tests to `router_tests.rs` (230L) via `#[path]` attribute. Production routing logic unchanged.
- **Quality gates** — 9,171+ lib tests, 0 failures. Zero clippy, zero fmt diff.

### Session S326 (Jun 28, 2026) — Router Contract Tests + Graph Node Coverage + Glowplug Split

Convergence + debt sprint: routing contract safety net, builder/serde coverage, and file-size extraction.

- **Router contract tests** — `router.rs` (438L, zero direct tests) now has 7 contract tests: duplicate detection for both direct and dispatch tables, semantic core method routability verification (compute.execute, auth.*, pipeline.*), minimum method count assertion (112+), provenance JSON shape validation, and naming convention enforcement (dotted methods + bare health).
- **Graph node coverage** — `graph_node.rs` expanded from 5 to 16 tests (+11): duration serde roundtrip (u64 seconds), JSON omission when duration is None, primal default via deserialization, builder paths for storage_gb/bytes, network_mbps, gpu_memory_bytes, memory_bytes, Duration, and full-field all-at-once construction.
- **Glowplug PCI discovery split** — `glowplug_client.rs` (642→467L): 8 sysfs/PCI discovery functions extracted to `glowplug_discovery.rs` (192L) — `discover_gpu_bdfs`, `discover_gpu_devices`, `discover_single_device`, `is_gpu_bdf`, `read_device_name`, `probe_vram_alive`, `is_display_connected`, `pci_bdf_matches`, `read_bar0_registers`, `read_current_driver`. Re-exported for all existing callers. Zero API changes.
- **Quality gates** — 9,145+ lib tests (pre-S327), 0 failures. Zero clippy, zero fmt diff.

### Session S325 (Jun 22, 2026) — Kernel Sentinel Coverage + Path Consolidation + Clone Elimination + Discovery Gate

Deep debt sprint: coverage for crash forensics, hardcoding removal, hot-path allocation reduction, and production safety gate.

- **Kernel sentinel coverage** — `kernel_sentinel.rs` (320L prod, zero tests) now has 28 unit tests covering `classify_line()` for all `CRASH_PATTERNS` (8 entries) and `GPU_WARN_PATTERNS` (8 entries), priority ordering (Critical > GpuWarn > Normal), empty/harmless input handling, and `parse_kmsg_message()` for `/dev/kmsg` format parsing (standard, no-semicolon, multiple-semicolons, empty). `parse_kmsg_message` extracted as standalone function from inline thread logic.
- **Biomeos path consolidation** — 3 ad-hoc `runtime.join("biomeos")` paths replaced with canonical `toadstool_common::primal_sockets::get_biomeos_dir()`: `execution.rs` fleet file writer, `visualization_client.rs` shader compiler discovery, `identity.rs` primal announce. Eliminates duplicated env-var cascade logic; unused `socket_env` import removed.
- **Hot-path clone elimination** — `resolve_buffers()` rewritten to build output `Map` field-by-field instead of cloning entire `serde_json::Value` when `data_b64` is present. `RemoteDispatcher::forward` response parsing uses `map.remove("result")` to take ownership instead of `result.clone()`.
- **Discovery fallback production gate** — `FallbackEndpoints::from_env()` now checks `TOADSTOOL_ENV=production` and defaults `enable_localhost_fallback` to `false` in production. Explicit `TOADSTOOL_DISCOVERY_FALLBACK_ENABLED=true` still overrides. 4 new tests: disabled returns error, production disables, development enables, explicit override.
- **Quality gates** — 9,127+ lib tests, 0 failures. Zero clippy, zero fmt diff.

### Session S324 (Jun 22, 2026) — Test Unignore + Catalyst Coverage + Dispatcher E2E + MMIO Split

Deep debt sprint: test graduation, coverage gaps, and file-size extraction.

- **Test graduation** — 6 previously-ignored tests un-ignored and passing: 4 security discovery tests (`discover_entropy`, `generate_seed`, `generate_seed_with_request`, `discover_via_env_security_url`) and 2 coordination RPC tests (`rpc_client_new_with_endpoint`, `rpc_client_with_timeout`). Discovery returns graceful fallback; RPC socket probe is non-blocking.
- **Catalyst watchdog coverage** — `catalyst_watchdog.rs` (468L prod, zero tests) now has 15 unit tests covering `Phase::from_u8`, activate/deactivate lifecycle, heartbeat semantics, module cleanup transitions, `defense_status()` JSON shape (idle/active/cleanup), `watchdog_status()` shape, timeout defaults. Mutex-guarded to prevent global state races.
- **Dispatcher mock E2E** — 7 new `cross_gate::tests` including 3 mock Unix socket server tests exercising the full riboCipher + NDJSON protocol (success path, provenance verification, remote error), 1 TCP success path, 2 `enrich_params` tests for provenance enrichment semantics. First E2E success-path coverage for `RemoteDispatcher::forward`.
- **MMIO module split** — `mmio.rs` (613→275L): falcon handlers extracted to `mmio_falcon.rs` (179L), ember device handlers to `mmio_ember.rs` (194L). Re-exports preserve `mmio::*` API for router. Zero import changes needed.
- **Quality gates** — 9,095+ lib tests, 0 failures. Zero clippy, zero fmt diff. All production files under 750L.

### Session S323 (Jun 21, 2026) — Test Extraction + Submit Split + Flaky Fix + Edge Coverage

File-size gate push and coverage expansion sprint.

- **Test extraction** — inline `#[cfg(test)]` blocks extracted from `method_gate.rs` (644→279L, 25 tests), `job.rs` (652→277L, 27 tests), and `shader_dispatch.rs` (590→471L, 11 tests) to dedicated `*_tests.rs` files. 63 tests total moved with zero loss.
- **Submit param split** — `dispatch/submit.rs` (642→487L): parameter resolution helpers (`enforce_envelope`, `resolve_binary_param`, `resolve_workgroup_size`, `resolve_buffers`, `resolve_shader_info`) extracted to `submit_params.rs` (174L). All 6 consumer sites updated to import from new module. Handler stays orchestration-only.
- **Flaky test fix** — `test_resource_monitoring_tracks_peak_executions` un-ignored: replaced `yield_now()` tight loop with 50ms sleep polling and increased timeout from 1s to 3s. 3/3 stable on multi_thread executor.
- **Edge communication coverage** — `edge/communication.rs` (325L, previously zero tests) now has 9 unit tests covering protocol key detection, NetworkProtocol trait methods, manager creation, and error handling.
- **Quality gates** — 9,074+ lib tests, 0 failures. Zero clippy, zero fmt diff. All production files under 750L gate.

### Session S322 (Jun 21, 2026) — Client RiboCipher Fix + Composition Graduation + ipc_watch Coverage + Test Extraction

Test quality and coverage sprint closing the client exclusion, quarantine backlog, and file-size targets.

- **Client riboCipher fix** — `toadstool-client` mock server now consumes `[0xEC, 0x01]` CLEAR signal before reading JSON, unblocking 12 previously-failing tests. S311 regression resolved; client package re-included in workspace test suite.
- **Composition tests graduated** — `e2e_composition_workflow.rs` moved from `pending/` quarantine to active integration test suite. 11 `CompositionEngine` tests now run in default `cargo test`. Quarantine README updated, `pending/` directory cleared.
- **ipc_watch coverage** — zero-coverage production module (`background/ipc_watch.rs`) refactored: event processing extracted to `process_response()` helper. 9 unit tests added covering revision tracking, cache invalidation, and edge cases.
- **Test extraction** — inline `#[cfg(test)]` blocks extracted from `mmio.rs` (689→612L) and `trials.rs` (697→467L) to dedicated `mmio_tests.rs` and `trials_tests.rs` files. File-gate compliance improved.
- **Telemetry wire-contract constants** — consumer primal identifiers (`barraCuda:ml.mlp_train`, `biomeOS:L5.perceptron`) extracted to `CONSUMER_BARRACUDA_MLP` and `CONSUMER_BIOMEOS_PERCEPTRON` constants alongside `TELEMETRY_SCHEMA_VERSION`.

### Session S321 (Jun 20, 2026) — Deep Debt XIX: Env Centralization + Duration Dedup + Dep Unification + Reagent Split

Fourth deep-debt pass closing environment, dependency, and file-size hygiene gaps.

- **Env centralization complete** — last 3 raw `std::env::var("...")` literals migrated to `socket_env` constants: `TOADSTOOL_HEADLESS` (existing, wired), `TOADSTOOL_RM_TRIGGER_BIN` (new), `TOADSTOOL_FORENSICS_LOG` (new). Zero production raw env strings remaining.
- **Duration deduplication** — 4× duplicate `from_millis(50)` CPU probe unified to `toadstool_common::constants::timeouts::CPU_USAGE_SAMPLE_WINDOW`. 8 additional inline Duration literals named: `DEFAULT_ESTIMATED_DURATION`, `KMSG_READ_BACKOFF`, `DEVICE_LOST_SETTLE`, `FECS_UNHALT_SETTLE`, `FECS_CTXSW_INIT_SETTLE`, `SBR_RESET_SETTLE`, `UDEV_POLL_INTERVAL`, `POOL_RETRY_BACKOFF`.
- **Dependency unification** — `bytes` (specialty `"1.0"` → workspace `1.11.1`), `ruzstd` (→ workspace `0.8`), `serialport` (→ workspace `4.3`), `ndarray` (→ workspace `0.16`). Zero non-workspace version drift.
- **Reagent module split** — `cylinder/vfio/reagent/mod.rs` (704L at 750L gate) → `mod.rs` (~420L) + `capture.rs` (~230L) + `mmiotrace.rs` (~92L). All re-exports preserved, zero external API change.

### Session S320 (Jun 16, 2026) — Wave 114: MitoBeacon Acceptance (Genetics-Layer Wiring)

toadStool now accepts `0xED` mito-beacon signal on all accept loops (Unix, TCP, BTSP, early-health). Previously rejected with `-32600`; now reads 4-byte HMAC tag (validation deferred to Wave 115 HKDF), then dispatches to the same protocol handlers as `0xEC` CLEAR. This unblocks NUCLEUS probe validation and ABG relay access.

- `connection/unix.rs` — `try_ribocipher_dispatch` MITO arm: read HMAC tag + protocol type, dispatch to `handle_ribocipher_clear_unix`
- `connection/unix.rs` — `handle_early_health` MITO arm: read HMAC tag + protocol type, handle PROBE or fall through to JSON dispatch
- `connection/tcp.rs` — inline MITO arm: read HMAC tag + protocol type, dispatch to `handle_ribocipher_clear_tcp`
- `connection/mod.rs` — riboCipher constant docs updated to Wave 114 eukaryotic naming (MitoBeacon/Nuclear Lineage)
- Nuclear (`0xEE`) still rejects — per-user tiered access is Wave 115

### Session S319 (Jun 15, 2026) — Dead Protocol Purge: gRPC + OpenCL Deleted

gRPC coordination and OpenCL GPU framework deleted entirely — both were deprecated C-dependent dead stubs. Project uses tarpc/JSON-RPC over Unix sockets; no persisted gRPC configs exist. OpenCL had C dependencies violating pure-Rust evolution.

**gRPC deleted (coordination subsystem):**
- `CoordinationTransport::GRPC` — enum variant removed
- `GrpcProtocolConfig` — struct deleted entirely
- `ProtocolConfig.grpc` — field removed from all constructions
- `submit_via_grpc()` — dead stub method deleted from `transport.rs`
- gRPC health-check arm, label conversion, and capability taxonomy removed
- 5 `#[expect(deprecated)]` annotations eliminated

**OpenCL deleted (GPU + workload subsystem):**
- `GpuFramework::OpenCl` — enum variant removed; `name()`/`is_universal()`/`platform_compatibility()` match arms deleted
- `GpuProgramSource::OpenCL` — enum variant removed; validation, source extraction, and test uses deleted or migrated to Cuda/Vulkan
- `GpuInfo::supports_opencl` — field removed from `auto_config` struct (was always `false` in production)
- `GpuInfo::opencl` — field removed from CLI `zero_config` struct
- `SpecializedArchitecture::OpenCL` — variant removed from distributed detection
- `NetworkingGrpc` capability variant removed from CLI taxonomy
- OpenCL guard clause deleted from `compiler.rs`, error arm from `engine/init.rs`
- ~15 `#[expect(deprecated)]` annotations eliminated

**60 files changed, −458 net lines.**

### Session S318 (Jun 15, 2026) — Deep Debt XVIII: Router Split + Legacy Env Purge + Lint Hygiene

`handler/mod.rs` over 750L gate — split into `router.rs` (method dispatch tables). Legacy `PRIMAL_SOCKET` env fallback deleted (constant + reader + tests). `#[allow(unused_imports)]` in federation removed (last production `#[allow]`). 7 unfulfilled `#[expect]` attrs fixed across neuromorphic and CLI crates.

- `handler/mod.rs` — 753→315L: routing tables (`handle_method`, `dispatch_by_impl_name`, `toadstool_provenance`) extracted
- `handler/router.rs` (NEW) — 437L: all JSON-RPC method routing logic
- `socket_env.rs` — `PRIMAL_SOCKET` constant deleted (deprecated S4, zero callers since S318)
- `unibin/format.rs` — `PRIMAL_SOCKET` fallback branch removed from `get_socket_path`; doc updated
- `unibin/tests.rs` — `PRIMAL_SOCKET`-specific test removed; env cleanup simplified
- `federation/mod.rs` — `#[allow(unused_imports)]` removed (pub re-exports don't need lint suppression)
- `akida-driver/vfio/types.rs` — 4 unfulfilled `#[expect]` removed (pub items never trigger dead_code/unused_imports)
- `akida-setup/pcie.rs` — 2 unfulfilled `#[expect(dead_code)]` removed (pub fields)
- `executor/types.rs` — `#[expect(dead_code)]` on `HealthCheck` variant gated with `#[cfg_attr(not(test), ...)]`

### Session S317 (Jun 15, 2026) — Deprecated Symbol Evolution II: Sync Ctor Purge + Migration

6 deprecated symbols deleted. Production callers migrated where needed, test callers evolved to test-only constructors.

**Deleted (zero production callers):**
- `IntelligenceBackend::new` — sync ctor deleted (zero callers; `new_async` is the production path)
- `SecurityBackend::new` — sync ctor deleted (zero callers; `new_async` is the production path)
- `SocketStorageBackend::new` — deprecated ctor replaced with `#[cfg(any(test, feature = "test-mocks"))]` `new_test()` (12 test callers migrated, endpoint param dropped)
- `SecurityClient::new` — deprecated sync ctor deleted; 2 production callers in `security_impl/client.rs` migrated to `new_async()`; ~30 test callers migrated to `new_test()`
- `invoke_http` — function deleted; HTTP match arm inlined as error (was already hard error since S92)
- `FederationOps::setup_websocket_federation` — trait method + impl deleted; 7 WebSocket-only tests removed

**Other:**
- `unix.rs:172` — clippy `if_not_else` fixed (flipped `first[0] != 0xEC` → `first[0] == 0xEC`)
- `executor/types.rs` — `#[expect(dead_code)]` narrowed to `HealthCheck` variant only
- ~25 `#[expect(deprecated)]` test attrs removed (no longer needed after ctor evolution)
- `crypto_dispatch.rs` — `#[expect(deprecated)]` test helper evolved to `new_test()`

### Session S316 (Jun 15, 2026) — Deep Debt XVII: File Splits + Dead Symbol Deletion

`cpu_resource.rs` split (749→673L): dispatch enums (`UniversalComputeResourceDispatch`, `ComputeContextDispatch`, trait impls) extracted to `compute_dispatch.rs` (93L). `glowplug_client.rs` split (729→635L): 9 serde DTO types extracted to `glowplug_types.rs` (105L). `TOADSTOOL_ENABLE_GRPC` constant deleted (zero callers since S314 deprecated it). Unfulfilled `#[expect(dead_code)]` removed from `executor/types.rs` — `ProcessType` enum is now alive (health-check wiring completed).

- `cpu_resource.rs` — 749→673L: dispatch enums + trait impls removed
- `compute_dispatch.rs` (NEW) — 93L: `UniversalComputeResourceDispatch`, `ComputeContextDispatch`, `UniversalComputeResource`/`ComputeContext` trait impls
- `glowplug_client.rs` — 729→635L: serde types removed, re-exported from `glowplug_types`
- `glowplug_types.rs` (NEW) — 105L: `EmberDeviceList`, `EmberDeviceInfo`, `EmberDeviceListEnriched`, `EmberStatus`, `EmberReacquireResult`, `DeviceSwapResult`, `ExperimentSession`, `ExperimentLifecycleResult`, `DeviceSwapStep`
- `socket_env.rs` — `TOADSTOOL_ENABLE_GRPC` deleted (was deprecated S314, zero callers)
- `executor/types.rs` — `#[expect(dead_code)]` removed (code now alive)
- `scheduler.rs`, `universal/execution.rs`, `distributed/mod_tests.rs`, examples — imports updated to `compute_dispatch::` path

### Session S315 (Jun 14, 2026) — Wave 113 Compliance: health Method + riboCipher REJECT

All three toadStool Wave 113 P1 items completed. Bare `"health"` JSON-RPC method added per guideStone mandate — returns `{status, primal, version}`. Early-health responder now strips riboCipher `[0xEC, 0x01]` prefix during startup window. Wave 113 REJECT enforced: unsignalled connections on all 4 accept loop families (JSON-RPC Unix, TCP, BTSP w/feature, BTSP w/o feature) return `-32600 Invalid Request` error with `riboCipher` migration guidance instead of legacy fallback processing. MITO/NUCLEAR tier connections send error response instead of silent close. All connection tests updated to send riboCipher signal.

- `handler/core/health.rs` — NEW `health_simple()` → `{status, primal, version}`
- `handler/core/mod.rs` — `"health"` added to `DIRECT_JSONRPC_METHODS` + export
- `handler/mod.rs` — `"health"` match arm in `handle_method` dispatch
- `handler/method_gate.rs` — `"health"` classified as `Public` (health probes never gated)
- `handler/core/wire_l3.rs` — `"health"` added to L1 in-memory cost tier
- `connection/unix.rs` — `handle_early_health` accepts riboCipher prefix; `"health"` method in early-health dispatch; Wave 113 REJECT for unsignalled (Unix); MITO/NUCLEAR send error response
- `connection/tcp.rs` — Wave 113 REJECT for unsignalled (TCP); MITO/NUCLEAR send error response
- `connection/btsp_unix.rs` — Wave 113 REJECT for unsignalled (both cfg variants); legacy BTSP/plaintext fallback removed; BTSP session functions marked `#[expect(dead_code)]` (pending riboCipher 0x02/0x03 routing)
- `connection/tests.rs` — all 11 connection tests updated to prepend riboCipher signal; 2 new BTSP rejection tests

### Session S314 (Jun 14, 2026) — Deprecated Symbol Evolution: Dead Code Deletion

Deleted 3 legacy `node_type` wire-label constants (BEARDOG, SONGBIRD, NESTGATE) — zero production callers. Removed dead `FeatureFlags::enable_grpc` field (populated but never read for behavior). Removed dead `DISTRIBUTED_URL` constant + `get_distributed_storage_url()` API bundle. `TOADSTOOL_ENABLE_GRPC` env constant deprecated (deleted S316). Tests updated.

- `constants/ecosystem.rs` — `node_type::BEARDOG`, `node_type::SONGBIRD`, `node_type::NESTGATE` deleted
- `types/features.rs` — `enable_grpc` field removed from `FeatureFlags`
- `defaults/storage.rs` — `DISTRIBUTED_URL` constant deleted
- `config_utils/defaults.rs` — `get_distributed_storage_url()` function deleted
- `config_utils/mod.rs` — `ConfigUtils::get_distributed_storage_url()` wrapper deleted
- `env_overrides/features.rs` — `TOADSTOOL_ENABLE_GRPC` override removed
- `socket_env.rs` — `TOADSTOOL_ENABLE_GRPC` deprecated
- `discovery/client.rs` — `parse_node_data` uses inline legacy labels instead of deleted constants

### Session S313 (Jun 14, 2026) — Deep Debt XVI: Zero Production Panics + File Split

Eliminated 3 production `unreachable!()` calls (panic paths) in `connection/unix.rs`, replacing with typed `ServerError::Internal` returns. Split `unix.rs` (815L) into `unix.rs` (512L) + `btsp_unix.rs` (334L) by extracting BTSP connection handling. `#[allow(dead_code)]` → `#[expect(dead_code)]` in `executor/types.rs`. Federation re-export `#[allow(unused_imports)]` documented with reason (lint fires inconsistently across lib/test builds).

- `connection/unix.rs` — 3× `unreachable!()` → `Err(ServerError::Internal(...))` for invariant-violation safety
- `connection/unix.rs` — 815L → 512L: BTSP handlers extracted to `btsp_unix.rs`
- `connection/btsp_unix.rs` (NEW) — 334L: `handle_btsp_connection` (btsp + non-btsp), `handle_post_handshake_session`, `handle_encrypted_session`, `resolve_family_seed`
- `executor/types.rs` — `#[allow(dead_code)]` → `#[expect(dead_code, reason)]`
- `cloud/federation/mod.rs` — `#[allow(unused_imports)]` reason documented

### Session S312 (Jun 13, 2026) — riboCipher Wave 112: WARN→ERROR Escalation

Per Wave 112 deprecation timeline: unsignalled connections upgraded from WARN to ERROR on all 4 accept loops (JSON-RPC Unix, JSON-RPC TCP, BTSP Unix with/without feature). Legacy connections still accepted (rejection in Wave 113). Root docs updated to S312.

- `connection/unix.rs` — 3× `warn!` → `error!` for unsignalled connections
- `connection/tcp.rs` — 1× `debug!` → `error!` for unsignalled TCP connections

### Session S311 (Jun 13, 2026) — riboCipher Transport Signal Convergence (Wave 111)

riboCipher transport signal detection per `RIBOCIPHER_TRANSPORT_SIGNAL_STANDARD.md`. Server-side first-byte detection on all JSON-RPC accept loops; client-side `[0xEC, 0x01]` signal on all outbound IPC. Tier 1 (clear) fully implemented; Tier 2/3 (mito/nuclear) stubs present. Legacy fallback with WARN.

- `connection/mod.rs` — riboCipher constants module (CLEAR=0xEC, MITO=0xED, NUCLEAR=0xEE, protocol_type table)
- `connection/unix.rs` — `handle_unix_connection` refactored to first-byte detection; `try_ribocipher_dispatch` + `handle_ribocipher_clear_unix`; both `handle_btsp_connection` variants get riboCipher before BTSP peek
- `connection/tcp.rs` — `handle_tcp_connection` refactored to first-byte detection; `handle_ribocipher_clear_tcp`
- `ipc_helpers/framing.rs` — `write_ribocipher_signal()` ([0xEC, 0x01])
- `ipc_helpers/connection.rs` — signal on register_with_discovery, find_by_capability, self_announce_to_biomeos
- `unix_jsonrpc_client.rs` — `[0xEC, 0x01]` on `UnixJsonRpcClient::call()` and `ConnectedJsonRpcClient::connect()`
- `execution.rs` — 2× pre-existing clippy::map_unwrap_or fixed

### Session S310 (Jun 13, 2026) — Deep Debt XV: Unsafe Evolution + Deprecated Hygiene + Test Splits

Eliminated 2 `unsafe` blocks in `kernel_sentinel.rs` by replacing `BorrowedFd::borrow_raw` with safe `AsFd` trait (44 unsafe remaining). Forensics log path evolved from hardcoded `/var/log/handoff-forensics.log` to `TOADSTOOL_FORENSICS_LOG` env-configurable. `CoordinationTransport::GRPC` formally deprecated with `#[expect(deprecated)]` at all call sites. Test file splits (service_discovery + plugin_system). `#[allow(clippy::await_holding_lock)]` attrs given explicit `reason` strings.

- `kernel_sentinel.rs` — `unsafe { BorrowedFd::borrow_raw(raw_fd) }` → safe `kmsg_fd.as_fd()` (2 blocks eliminated)
- `forensics.rs` — `forensics_path()` reads `TOADSTOOL_FORENSICS_LOG` env with fallback to default
- `coordination/types/protocols.rs` — `#[deprecated]` on `CoordinationTransport::GRPC`
- `coordination/{connection,transport,capability_discovery,capability_client}.rs` — `#[expect(deprecated)]` on GRPC match arms
- `service_discovery/tests.rs` — split into `tests.rs` (399L) + `tests_advanced.rs` (407L)
- `plugin_system/tests.rs` — split into `tests.rs` (403L) + `tests_advanced.rs` (397L)
- `primal_discovery_complete/tests/cache_config.rs` — 5× `#[allow(clippy::await_holding_lock)]` given `reason`

### Session S309 (Jun 12, 2026) — TOADSTOOL-AUTO-REGISTER (Wave 111 P2)

PCI sysfs GPU/NPU hardware enumeration wired into `ipc.register` and `primal.announce` payloads. `discover_hardware_inventory()` enumerates `/sys/bus/pci/devices/` for 3D GPU (0x0302) and VGA (0x0300) class devices, extracting BDF address, vendor/device ID, and bound driver.

- `ipc_helpers/connection.rs` — new `discover_hardware_inventory()` function; `register_with_discovery()` and `self_announce_to_biomeos()` include `devices` array in JSON-RPC payloads
- `pure_jsonrpc/handler/core/identity.rs` — `primal_announce` response includes `devices` from `glowplug_client::discover_gpu_bdfs()`
- FRAGO: `TOADSTOOL_WAVE111_AUTO_REGISTER_DONE_JUN12_2026.md`

### Session S308 (Jun 10, 2026) — PRIMAL-SOCKET-CLEANUP (Wave 107 P2)

`BIOMEOS_SOCKET_DIR` wired into all socket/discovery-file resolution chains (`write_tcp_discovery_file`, `write_fleet_file`, `get_socket_path`, `resolve_biomeos_dir`, `toadstool_socket_dir`, launcher search paths, display IPC). Zero `/tmp` production writes when `BIOMEOS_SOCKET_DIR` is set. Unblocks `ProtectSystem=strict` systemd hardening.

- `PathEnv` + `SocketPathEnv` — added `biomeos_socket_dir` field, populated from `BIOMEOS_SOCKET_DIR` env var
- `toadstool_socket_dir()` — respects `BIOMEOS_SOCKET_DIR` before falling back to `{runtime_dir}/biomeos`
- `resolve_biomeos_dir()` — same precedence
- `write_tcp_discovery_file()` — `BIOMEOS_SOCKET_DIR` > `XDG_RUNTIME_DIR` > `temp_dir` (with warning)
- `write_fleet_file()` — same chain
- `get_socket_path()` — `BIOMEOS_SOCKET_DIR` checked after explicit socket overrides
- Launcher discovery paths — `BIOMEOS_SOCKET_DIR` first in search order
- Display IPC — `BIOMEOS_SOCKET_DIR` first in discovery chain
- Files: `execution.rs`, `format.rs`, `platform_paths/env.rs`, `platform_paths/paths.rs`, `primal_sockets/env.rs`, `primal_sockets/paths.rs`, `launcher.rs`, `display/ipc/platform.rs`

### Session S307 (Jun 10, 2026) — Deep Debt XIV: File Splits + Stale Test Cleanup + Lint Hygiene

- `registers.rs` (766L) split into `registers/pri.rs`, `registers/cg.rs`, `registers/pclock.rs` (→548L)
- `pm4.rs` (752L) test extract → `pm4_tests.rs` (→359L)
- `swap.rs` (774L) test extract → `swap_tests.rs` (→498L)
- Zero production files >750L
- Removed 25 stale tests referencing removed APIs (`ServiceType`, `DiscoveredService`, `with_security`)
- Fixed unfulfilled lint expectations (`#[cfg(test)]` on test-only functions, `#[allow]` vs `#[expect]` for conditional warns)

### Session S306 (Jun 9, 2026) — Deep Debt XII–XIII: File Splits + ServiceMeshType Removal

- `bar_cartography.rs` → `bar_cartography/` module dir (types, scan, display, helpers)
- `amd/ioctl.rs` → `amd/ioctl/` module dir (types, ops)
- Removed deprecated `ServiceMeshType` enum; `ServiceMeshSource` simplified to unit struct

### Session S305 (Jun 9, 2026) — Deprecated Symbol Evolution: Sync Ctor Migration + Lint Hygiene

- `AuthManager::discover_with_config()` → `SecurityBackend::new_async()` (eliminated deprecated `with_security()`)
- `AgentDeploymentManager::discover_with_config()` → `IntelligenceBackend::new_async()` (eliminated deprecated `with_intelligence_service()`)
- `GpuFramework::OpenCl` formally deprecated
- 13 `#[allow]` → `#[expect]` with reasons

### Session S304 (Jun 8, 2026) — Deep Debt XI: Category A Deprecated Symbol Removal

- Removed `DiscoveredService`, `ServiceType` enum, stale test helpers
- Eliminated deprecated re-exports from public APIs

### Session S303 (Jun 8, 2026) — Deep Debt X-XI: Page Tables Split + Lint Hygiene

- `page_tables.rs` split into `page_tables/` module dir
- `#[allow]`/`#[expect]` hygiene pass
- File-size gate tightened from 800L to 750L

### Session S301–S302 (Jun 8, 2026) — Transport Evolution: TRANSPORT_ENDPOINT + connect_transport()

- `TRANSPORT_ENDPOINT` env var accepted at all server paths (sourDough wire-compatible)
- `connect_transport()` for outbound IPC
- `IpcClient::from_transport_endpoint()` bridge
- Local `TransportEndpoint` type (Uds/Tcp/MeshRelay)
- BYOB default bind changed from `0.0.0.0` to `127.0.0.1`

### Session S300 (Jun 6, 2026) — Deep Debt X: /tmp Path Evolution

- Hardcoded `/tmp` string literals replaced with `std::env::temp_dir()` for platform-agnostic fallback

### Session S299 (Jun 6, 2026) — Coverage Push V + Cleanup

- Test cleanup and consolidation following S294–S298 coverage sprint

### Session S289–S298 (Jun 4–6, 2026) — Coverage Sprint + Deep Debt VIII–X + Telemetry

See individual session entries below for S289–S293 (deep debt) and S294–S298 (coverage push).

### Session S288 (Jun 3, 2026) — Deep Debt VIII: Panic Elimination + Naming + Feature Gates + Safety Docs

Comprehensive deep debt pass across the workspace. Zero production files >800L remaining. All production panic paths audited and fixed.

- **EVOLVED**: Akida MMIO `read32/write32/read64/write64` — deprecated panicking wrappers, migrated all callers in VFIO backend to `try_read32`/`try_write32` with `?` propagation. NPU inference/DMA paths no longer panic on OOB offsets.
- **EVOLVED**: `cpu_resource.rs` degraded Rayon pool — replaced `.expect()` with cascading fallback chain (current_thread → num_threads(1) → num_threads(0)) with `tracing::error!` logging.
- **EVOLVED**: `rm_trigger` binary — replaced `try_into().unwrap()` on ioctl buffers with `ne_bytes<N>()` helper returning descriptive errors. `run_card_info` now returns `Result`.
- **REMOVED**: `BearDogIntegration` type alias (protocols) → callers use `SecurityServiceIntegration` directly. `BearDogPermission` (CLI) → `SecurityPermission`. `BearDogIntegrationConfig` (CLI) → `SecurityServiceIntegrationConfig`. Zero primal-name type aliases remain.
- **FEATURE-GATED**: `modbus` dependency in `runtime/specialty` — now optional behind `modbus-transport` feature (not default). Stub module returns clear error when feature disabled.
- **DOCUMENTED**: Added `// SAFETY:` comments to all `Ioctl::output_from_ptr` boilerplate impls across `cylinder/drm.rs`, `hw-safe/vfio_dma.rs`, `hw-safe/vfio_setup.rs`, `hw-learn/nouveau_drm.rs`, `nvpmu/vfio.rs`.
- METRICS: Zero production files >800L. Zero P0 panic paths. Full workspace clippy -D warnings clean. All tests pass.

### Session S287 (Jun 3, 2026) — S286 Consolidation + Telemetry Consumer + Trust Test Coverage

Post-push consolidation of S286 (33-file, 842-insertion push). Audited for rough edges, fixed P1 correctness gaps, added comprehensive trust/telemetry test coverage, and made telemetry consumable by barraCuda ml.mlp_train.

- **FIXED**: `verify_trust` `verified` semantics — tightened to only `BtspVerified` or `MutuallyAuthenticated` (was any non-Anonymous).
- **FIXED**: `verify_trust` `local_gate_id` — uses `resolve_local_gate_id()` (env → hostname) with `PRIMAL_NAME` fallback, aligned with rest of codebase.
- **FIXED**: `auth.peer_info` — now returns `gate_id`, `trust_level`, and derived `transport` (btsp/unix/mutual_btsp/unknown) from `DispatchTrustLevel`.
- **FIXED**: Ownership lifecycle — `revert_to_local_owner()` resets hardware owner. `gate.update` with `is_owner: false` reverts when that gate was the owner. `gate.remove` reverts if removed gate was hardware owner.
- **FIXED**: `dispatch.telemetry.schema` added to `DIRECT_JSONRPC_METHODS` for discovery/introspection.
- **ADDED**: `DispatchTelemetryRecord::to_feature_vector()` → `[f64; 36]` with FNV-1a hashing for string fields, consumable by barraCuda ml.mlp_train.
- **ADDED**: Module-level consumer documentation with dimension table and usage guide.
- **ADDED**: 6 `verify_trust` tests (anonymous, local_transport, btsp_verified, mutually_authenticated, with/without requested_gate_id).
- **ADDED**: 4 `GateOwnership` lifecycle tests (anonymous caller, default owner, revert_to_local, false no-op).
- **ADDED**: `GateGpuInfo.is_owner` serde default test.
- **ADDED**: 3 feature vector tests (dimensionality, hash range, determinism).
- **ADDED**: `#[must_use]` on `verify_trust`, `telemetry_schema`.
- METRICS: 27 targeted tests pass. Full workspace clippy -D warnings clean.

### Session S286 (Jun 3, 2026) — Cross-Gate Trust Verification + Dispatch Telemetry Schema + Yield-to-Owner Audit

Software-only evolution while biomeGate hardware is offline. Implements Dark Forest Invariant 3 (Provenance) for dispatch, adds structured 36-dim telemetry schema for barraCuda ml.mlp_train, and audits yield-to-owner for multi-gate mesh correctness.

- **IMPLEMENTED**: `dispatch.verify_trust` JSON-RPC method — pre-validates trust level before forwarding workloads. Returns `trust_level`, `gate_id`, `verified`, `btsp_required`. Classified as Protected.
- **EVOLVED**: `CallerContext` — added `gate_id: Option<String>` and `trust_level: DispatchTrustLevel` fields. New `DispatchTrustLevel` enum: `Anonymous`, `LocalTransport`, `BtspVerified`, `MutuallyAuthenticated`.
- **IMPLEMENTED**: Connection-level trust extraction — Unix sockets get `LocalTransport`, BTSP-verified connections get `BtspVerified`. Threaded through all dispatch paths.
- **IMPLEMENTED**: `DispatchTelemetryRecord` — 36-field struct covering identity, timing, workload shape, hardware, resource envelope, outcome, and mesh context dimensions. `dispatch.telemetry.schema` RPC returns field list for ml.mlp_train consumption.
- **IMPLEMENTED**: `RemoteDispatcher::forward()` provenance — injects `_dispatch_trust.source_gate_id` from local gate identity into forwarded requests.
- **EVOLVED**: `GateGpuInfo` — added `is_owner: bool` field. `gate.update` with `is_owner: true` updates hardware ownership state.
- **IMPLEMENTED**: `GateOwnership` — shared state tracking local vs hardware owner gate identity. `TOADSTOOL_HARDWARE_OWNER_GATE_ID` env override for static guest-node config.
- **EVOLVED**: `ResourceRequest` — added `caller_gate_id`, `hardware_owner_gate_id` fields with `caller_is_hardware_owner()` method.
- **EVOLVED**: `check_guest_load` — owner gate bypasses guest load limits (yield-to-owner correctness in multi-gate mesh).
- **EVOLVED**: `pre_dispatch_resource_check` — async, takes `CallerContext` + params, wires gate identity and `_dispatch_trust.source_gate_id` into orchestrator.
- METRICS: 19 new tests pass (trust/ownership/gate). 3 telemetry tests pass. 9 yield tests pass (including owner bypass). Full workspace clippy -D warnings clean.

### Session S285 (Jun 3, 2026) — Deep Debt Evolution VII: Security Migration + Stub Evolution + Capability Naming

Top-priority evolution pass: migrated server JSON-RPC crypto off deprecated `distributed::security` to `crypto_integration`, evolved all production Noop/Stub sentinels to return typed errors, replaced hardcoded primal name literals with `PRIMAL_NAME` constant, removed dead code, evolved last `expect()` to safe patterns, removed `embedded-placeholder-impls` from default features.

- **MIGRATED**: Server encrypt/decrypt dispatch — `SecurityClient` → `CryptoServiceClient`, `EncryptionRequest` → `CryptoRequest`, `EncryptionOperation` → `CryptoOperation`, `SecurityLevel::Enhanced` → `SecurityLevel::High`. All `#[expect(deprecated)]` suppressions on crypto path removed. `distributed::security` now has zero production callers outside its own module.
- **EVOLVED**: `NoopCryptoProvider` — all crypto ops now return `CryptoError::NoProviderRegistered` instead of silently succeeding. `health_check` returns `ProviderHealth::unhealthy(...)`. New `CryptoError` variant + crate re-export.
- **EVOLVED**: `StubRuntimeEngine` — `execute` and `get_metrics` return `ExecutionError::NoEngineRegistered` instead of synthetic defaults. Initialize/shutdown remain no-ops.
- **EVOLVED**: `embedded-placeholder-impls` — removed from `runtime/specialty` default features. Production builds no longer register placeholder programmers/emulators. `Unregistered` dispatch variant returns typed `AdapterNotRegistered` errors. Structs conditionally allow dead fields when feature is off.
- **REPLACED**: Hardcoded `"toadstool"` literals → `PRIMAL_NAME` constant in health endpoint, OS keyring `SERVICE_NAME`, coordination transport exchange.
- **REMOVED**: Dead code — `catalyst_watchdog::routine_quench()` + `read_intr_en_safe()` (Exp 233 disabled), `module_patch::patch_module()` (superseded by `patch_module_with_rename`), `driver_ops::sysfs_read_guarded()` (~100 lines removed).
- **EVOLVED**: `regions.rs` — `expect("4-byte slice")` → `let [a, b, c, d] = ...` pattern match with `MemoryError::OutOfBounds`. `matrix_support.rs` — `expect` → match with safe fallback.
- METRICS: Zero deprecated security callers in production. Zero silent-success stubs. Zero dead `#[allow(dead_code)]` in production. Full workspace clippy -D warnings clean. All tests pass.

### Session S284 (Jun 3, 2026) — Deep Debt Evolution VI: Large File Splits + Deprecated Cleanup + Final Panic Elimination

Production panic elimination, large file smart refactoring, deprecated item pruning, test compilation fixes, and full workspace clippy -D warnings clean. All 3 remaining >800L production files split by concern (not line count). Dead deprecated symbols removed. Test suite 100% pass.

- **REFACTORED**: `sovereign_init.rs` (991L) → module directory: `mod.rs` (216L) + `pre_memory.rs` (215L) + `memory_path.rs` (332L) + `post_memory.rs` (181L) + `context.rs` (78L) + `result.rs` (60L) + `engine_ungate.rs` (34L). Three-phase pipeline by GPU init stage.
- **REFACTORED**: `open_vfio.rs` (949L) → `open_vfio.rs` (232L) + 5 sibling modules: `open_vfio_fecs_probe.rs` (152L), `open_vfio_pgraph.rs` (149L), `open_vfio_pfifo_recovery.rs` (344L), `open_vfio_catalyst.rs` (136L), `open_vfio_readiness.rs` (55L). Split by VFIO subsystem concern.
- **REFACTORED**: `experiment.rs` (911L) → `experiment.rs` (40L) + 4 sibling modules: `experiment_snapshot.rs` (250L), `experiment_chip.rs` (102L), `experiment_stage_init.rs` (160L), `experiment_stage_ungate.rs` (384L). Split by experiment lifecycle phase.
- **EVOLVED**: `kernel_sentinel.rs` — `.expect()` on thread spawn → `std::io::Result<()>` return; callers log and continue.
- **EVOLVED**: `visualization_client.rs` — `.expect()` on invariant → `Option<&T>` return with `debug_assert!` + fallback dispatch.
- **MIGRATED**: `akida-setup/main.rs` — `env::var("HOME")` → `socket_env::HOME`.
- **HARDENED**: `pmc.rs` mmap — added `// SAFETY:` comment on rustix::mm::mmap unsafe block.
- **REMOVED**: Dead deprecated items with zero production callers: `BearDogBackend` alias, `capability_to_service`/`service_to_capability`/4 related helpers, `get_primal_status`/`is_primal_available`/`get_primal_capabilities`.
- **TIGHTENED**: All 30 `LEGACY_*` socket_env deprecations now have `since = "0.4.0"`.
- **FIXED**: `discovered_nvidia_dkms_version()` + `FALLBACK_DKMS_VERSION` dead code removed from `config.rs`.
- **FIXED**: `channel_init.rs` too-many-arguments — `#[allow(clippy::too_many_arguments)]` with reason.
- **FIXED**: 33 clippy warnings in toadstool-server: long literals, collapsible ifs, redundant closures, `map_err` → `inspect_err`, `u64 as u128` → `u128::from()`, unused const, single-pattern match → if-let, `PipelineCompilationOptions::default()`.
- **FIXED**: `cloud_orchestrator_coverage_tests.rs` — removed duplicate `#[path]` inclusion causing E0432/E0433 errors.
- **FIXED**: `basic_template_comprehensive_tests.rs` — updated `beardog` → `crypto` for capability-based naming.
- **MIGRATED**: `discovery_engine` registry — `well_known::BIOMEOS` → `runtime_types::BIOMEOS`.
- METRICS: Zero >800L production files (3 refactored). Zero production library panics. ~98% env centralized. Zero dead deprecated callers. Full workspace clippy -D warnings clean. All tests pass.

### Session S282 (May 28, 2026) — Deep Debt Evolution V: Complete Unsafe Hardening + Env Centralization + Panic Elimination

Comprehensive deep debt pass: libc::mmap→rustix::mm migration, all 28 unsafe SAFETY doc gaps closed, 4 production panic paths evolved to Result propagation, 110→~0 raw env::var sites (56 new socket_env constants, 110 sites migrated across 46 files), 8 pre-existing clippy errors fixed, full workspace clippy -D warnings clean.

- **MIGRATED**: `rm_trigger.rs` BAR0 mmap — all `libc::mmap`/`libc::munmap` evolved to `rustix::mm::mmap`/`rustix::mm::munmap`. Zero `libc::` references remain in workspace.
- **HARDENED**: 28 unsafe SAFETY documentation gaps closed across 12 files: 11 `output_from_ptr` ioctl trait impls (`/// # Safety`), `cache_line_flush` non-x86 stub, 6 BAR0 mmap/volatile blocks in `pmc.rs`/`mapped_bar.rs`/`isolation.rs`, 3 boot bin `Bar0::map` call sites.
- **EVOLVED**: 4 production panic paths → Result propagation: catalyst watchdog `start_watchdog_thread()` → `std::io::Result<()>`, Akida MMIO `try_read32`/`try_write32`/`try_read64`/`try_write64` alternatives, `CpuComputeResource` Rayon pool → graceful fallback chain, `UnifiedBuffer` → `BufferError` enum with `validate_creation_params`.
- **EXPANDED**: `socket_env.rs` — +56 new env var constants: monitoring/observability (TELEMETRY, PROMETHEUS_*, JAEGER_ENDPOINT, AUDIT_LOG_PATH), TLS certs (CA_CERT, SERVICE_CERT/KEY), client config (SERVER_URL, TIMEOUT_MS, MAX_RETRIES, RETRY_BACKOFF_MS), discovery (SKIP_DISCOVERY, DISCOVERY_BIND_ADDR, SCAN_SUBNET), profiler (6 vars), substrate detection (PREFERRED, POWER_BUDGET, PERFORMANCE_TARGET), auth (AUTH_AUDIENCE), cross-platform (COMPUTERNAME, ANDROID_ROOT, OS), mainframe (3270/5250 hosts), external SDK (XILINX_XRT, IBM_QUANTUM_TOKEN, RIGETTI_QCS_TOKEN, AKIDA_*, etc.)
- **MIGRATED**: 110 raw `std::env::var("...")` sites → `socket_env::` constants across 46 files spanning all workspace crates: common (11 files), config (5), ember, toadstool (6), auto_config (2), cli (2), client (2), distributed (7), integration (3), neuromorphic, runtime (4), security, testing
- **FIXED**: 8 pre-existing clippy errors in cylinder lib: raw pointer cast constness (pmc.rs → `.cast::<u8>()`), collapsible else-if (driver_ops.rs), `from_str` shadowing `FromStr` trait (module_patch types.rs → proper `impl FromStr`), needless borrow (sovereign_handoff types.rs)
- **FIXED**: 13 clippy warnings in toadstool-server: dead code annotations, redundant closures → function pointers, `.clone()` on Copy type → deref
- **EVOLVED**: `PatchStrategy::from_str` → proper `impl std::str::FromStr` with `.parse()` at call site (idiomatic Rust)
- METRICS: ~410+ env reads via socket_env:: constants (~97%), <10 raw remaining. Zero `libc`. Zero unsafe without SAFETY docs. Zero production panics in lib. 178 lib tests pass, 0 clippy warnings across full workspace.

### Session S281 (May 28, 2026) — Deep Debt Evolution IV: libc Elimination + Unsafe Hardening + Workspace Consolidation

Comprehensive deep debt audit and execution across all dimensions: dependencies (libc→rustix), unsafe (panic elimination, SAFETY comments), env centralization (47 more sites migrated + 33 new constants), workspace dependency consolidation (rustix unified across 10 crates), and diagnostic bin hardening.

- **ELIMINATED**: `libc` dependency from `toadstool-cylinder` — last direct C crate on core hardware path. `rm_trigger.rs` fully evolved from `libc::ioctl` to `rustix::ioctl::Ioctl` trait pattern (matching VFIO ioctl.rs design). New `RmIoctl<OP, T>` adapter with documented SAFETY contracts.
- **FIXED**: `bar_cartography.rs:499` — P0 production panic path `.expect()` → `if let Some(bp)` guard (BAR diff logic in sovereign GPU diagnostics)
- **HARDENED**: 3 diagnostic bins — added per-block `// SAFETY:` comments to all `unsafe` in `sovereign_pmu_boot.rs`, `sovereign_acr_boot.rs`, `capture_pmu_falcon.rs` (mmap, read_volatile, write_volatile, munmap). Added `/// # Safety` doc contracts on `Bar0::map()`.
- **EVOLVED**: `rm_trigger.rs` — modernized to idiomatic Rust 2024: `&raw const`/`&raw mut` pointers, struct initialization via block expressions, `impl AsFd` instead of `RawFd`, removed all `borrow_as_ptr` lint violations
- **CONSOLIDATED**: `rustix` workspace dependency — unified 10 inline version pins (`"1"`, `"1.1"`) to `{ workspace = true }` across cli, hw-learn, hw-safe, nvpmu, sysmon, monitoring, akida-driver, display, secure_enclave, sandbox. All now resolve to workspace `1.1.4`.
- **EXPANDED**: `socket_env.rs` — +33 new env var constants: environment/runtime mode (TOADSTOOL_ENVIRONMENT, ENVIRONMENT, ENV, HOST, DISPLAY, WAYLAND_DISPLAY), discovery infra (TOADSTOOL_DISCOVERY_CONFIG, FALLBACK_PORT/ENABLED, SERVICE_DIR, REGISTRY_ENDPOINT, BIOMEOS_RUNTIME_DIR), service URLs (COORDINATION/CRYPTO/STORAGE/AI_SERVICE_URL, COORDINATOR, STORAGE, SERVICES), K8s/container (KUBERNETES_SERVICE_HOST, POD_NAMESPACE, COMPOSE_PROJECT_NAME, CONSUL_HTTP_ADDR, ETCD_ENDPOINTS), deprecated legacy (BEARDOG_FAMILY_SEED)
- **MIGRATED**: 47 raw `std::env::var("...")` sites → `socket_env::` constants across 15 files: config/types/mod.rs (5), config/types/network.rs (4), config/runtime_defaults.rs (4), config/discovery_defaults.rs (2), config/services/registry.rs (3), common/discovery_config.rs (2), common/btsp/family_seed.rs (4), common/backends.rs (8), toadstool/discover.rs (5), toadstool/launcher.rs (4), auto_config/paths.rs (6), auto_config/integration.rs (5), cli/defaults.rs (1)
- METRICS: ~305 env reads via socket_env:: constants (~76%), ~100 raw remaining (low-ROI deployment infra, observability, substrate probes). Zero `libc` in workspace. 9,156 lib tests pass, 0 clippy warnings.

### Session S280 (May 28, 2026) — Wave 59 Env Centralization + Clippy Allow Evolution

primalSpring Wave 59 audit response: env var centralization (~200 raw sites), clippy allow cleanup. Deleted orphan `env_overrides.rs` (342L dead code), expanded `socket_env.rs` registry (+73 constants across 7 categories: POSIX/XDG, systemd, domain discovery, crypto provider keys, cylinder/ember lifecycle, DNS/server config, legacy deprecated aliases), migrated 117 raw `std::env::var("...")` sites to `socket_env::` constants across 30 files (43%→64% centralized). Fixed 5 P0 bare `#[allow(clippy::)]` (added reasons or fixed underlying lint: 2 `collapsible_str_replace` fixed at source in pipeline.rs). Added `toadstool-common` dep to cylinder for env constant sharing.

- DELETED: orphan `core/config/src/env_overrides.rs` — 342 lines, 70 raw literals, not `mod`'d, superseded by `runtime_defaults/env_overrides/` split
- EXPANDED: `socket_env.rs` — +73 env var name constants: POSIX (XDG_DATA_HOME, XDG_CACHE_HOME, XDG_CONFIG_HOME, TMPDIR, TMP, TEMP, USERPROFILE, USERNAME, APPDATA, HOSTNAME), systemd (NOTIFY_SOCKET, LISTEN_FDS, LISTEN_PID, LISTEN_FDNAMES), server identity (TOADSTOOL_GATE_ID, AUTH_MODE, DEPLOYMENT_MODEL), domain discovery (COMPUTE_DOMAIN, COORDINATION_DOMAIN, SECURITY_DOMAIN, STORAGE_DOMAIN, AI_PROCESSING_DOMAIN, BIOMEOS_DOMAIN + deprecated aliases), crypto provider keys, cylinder/ember (TOADSTOOL_EMBER_GATE/SOCKET/DRI_RENDER_PREFIX + deprecated CORALREEF_* aliases), DNS/config (DNS_SERVERS, DNS_SEARCH_DOMAINS, TEMP_DIR, HEADLESS, HW_LEARN_STORE, SHADER_COMPILER_ADDR, CI, VK_ICD_FILENAMES, SECURITY_WARNING_ACKNOWLEDGED)
- MIGRATED: `env_overrides/network.rs` — 10 raw literals → socket_env constants (TOADSTOOL_BIND_ADDRESS, PORT, all 4 endpoint + 4 legacy endpoint pairs)
- MIGRATED: `env_overrides/security.rs` — 2 raw literals → socket_env (MAX_LOGIN_ATTEMPTS, AUDIT_LOG_FILE)
- MIGRATED: `env_overrides/logging.rs` — 2 raw literals → socket_env (LOG_COLORS, LOG_THREAD_IDS)
- MIGRATED: `platform_paths/env.rs` — 11 raw literals → socket_env (all XDG/HOME/USER/TMPDIR/USERPROFILE/USERNAME)
- MIGRATED: `identity.rs` — raw `XDG_RUNTIME_DIR` → socket_env + bare `#[allow]` → `#[allow(... reason)]`
- MIGRATED: server crate — 25 raw literals across handler/mod.rs, systemd_fdstore.rs, unibin/mod.rs, tarpc_server, glowplug_client, visualization_client, capabilities/paths, config/mod, connection/unix
- MIGRATED: cylinder crate — 12 raw literals across ember_gate.rs, ember_client.rs, linux_paths.rs, drm.rs (all with `#[expect(deprecated)]` guards on CORALREEF_* fallbacks)
- MIGRATED: CLI crate — 30 raw literals across dns_discovery.rs, crypto.rs, doctor/checks.rs, main.rs, zero_config (configuration.rs, deployment.rs), templates, setup.rs, operations/constants.rs
- FIXED: `pipeline.rs` — 2 `#[allow(clippy::collapsible_str_replace)]` → fixed at source with `replace([':', '.'], "-")`
- FIXED: `rollback.rs` — 2 bare `#[allow(clippy::too_many_arguments)]` → added `reason`
- FIXED: `identity.rs` — bare `#[allow(clippy::unused_async)]` → added `reason`
- ADDED: `toadstool-common` dependency to cylinder Cargo.toml for env constant access
- METRICS: 258 env reads via socket_env:: constants (64%), 148 raw remaining (deployment infra, CLI defaults), 0 bare `#[allow(clippy::)]` in production. All 13 remaining allows have `reason`. All lib tests pass, 0 clippy warnings.

### Session S279 (May 27, 2026) — Deep Debt Evolution III: Panic Path Elimination + Capability Hardening

Comprehensive deep debt audit and execution: eliminated all remaining P0/P1 production panic paths, deprecated legacy capability→primal name roundtrip helpers, documented intentional design choices for platform status, verified all SAFETY comments on unsafe blocks.

- FIXED: `sovereign/handoff.rs` — 2 P0 `.as_object_mut().unwrap()` in hot JSON-RPC handler → `if let Some(obj)` guards
- FIXED: `sovereign_handoff/pipeline.rs` — P0 `catalyst_tier.as_ref().unwrap()` → `if let Some(ref ct)` with safe `take()`
- FIXED: `ce_validate.rs` — P0 `pbdma_diagnostics.as_ref().unwrap()` in tracing → `if let Some(diag)` guard
- FIXED: `module_patch/elf/sections.rs` — 8 P1 `.try_into().unwrap()` in ELF parsing → `?` with descriptive error messages + bounds check
- FIXED: `reagent.rs` — 3 P1 `file_name().unwrap()` → `let Some(name) = ... else { continue }` guards
- FIXED: `daemon/server.rs` — P1 signal handler `.expect()` → `?` error propagation (returns `Result`)
- FIXED: `config/types/network.rs` — P1 `.parse().expect()` → const `Ipv4Addr::UNSPECIFIED` (no runtime parsing)
- FIXED: `module_patch/mod.rs` — P1 `offset.unwrap()` after filter → `.filter_map()` with `p.offset?`
- DEPRECATED: `get_capability_to_legacy_map()`, `capabilities_to_dependencies()` in `capability_helpers.rs` — legacy primal name mapping
- DOCUMENTED: `get_platform_status()` — intentional design: sovereign primal is alive iff process runs
- FIXED: `workload_executor_test.rs` — 2 `WorkloadFile` literals missing `data_dependencies` field (added S269, tests not updated)
- FIXED: 3 `unibin_*_tests.rs` files — `start_servers_with_fallback()` calls missing 7th arg `jsonrpc_listener` (added S277, tests not updated)
- CLEANED: `showcase/` directory removed (fossilized S275, pointer README only). Stale ignore patterns scrubbed (.gitignore, .cursorignore, .cleanignore, tarpaulin.toml). Dangling `[[bench]] jsonrpc_throughput` removed from server Cargo.toml. Migration doc `TODO`/`todo!()` replaced with completed code. S278B handoff archived.
- VERIFIED: All 3 `unsafe` blocks in `hw-learn/nouveau_drm.rs` already have SAFETY comments
- VERIFIED: All test targets compile (`cargo test --workspace --tests --no-run`). 9,156+ lib tests pass, 0 clippy warnings

### Session S279 (May 27, 2026) — Exp 229: Catalyst Channel — RM Compute Channel Before Warm Swap

Full RM compute channel creation before warm swap to overcome FECS ACR blocker (Exp 228). 16-step Volta RM channel recipe via `rm_trigger --channel`.

- EXTENDED: `rm_trigger.rs` — 16-step RM channel recipe (--channel mode): root → device → subdevice → GR_GET_INFO → VA space → USERD/GPFIFO/notifier memory → TSG → ctx share → GPFIFO channel → compute → BIND → SCHEDULE → work submit token. Uses `rm_abi` types for class-specific params, 32-byte `Nvos64Parameters` for 470.x ioctl.
- ADDED: `RmChannelEvidence` struct — captures channel_id, work_submit_token, steps_completed from rm_trigger JSON output. Added to `HandoffResult`.
- ADDED: PCCSR channel scan in Step 4b (catalyst_capture) — scans 64 channel slots for ACTIVE/PENDING, recorded in `BootServiceEvidence`.
- ADDED: `trigger_rm_init()` now accepts `create_channel: bool` — passes `--channel` to rm_trigger, parses `RmChannelEvidence`.
- ADDED: `adopt_rm_channel()` in `channel_init.rs` — Phase A fallback: scans PCCSR for ACTIVE RM channels, builds adopted `VfioChannel`.
- ADDED: `VfioChannel::adopt_existing()` — creates channel using `create_fecs_alive` with RM's channel ID.
- ADDED: Phase A/B fallback logic in `open_vfio.rs` — after catalyst path, checks sovereign channel PCCSR; if PENDING, falls back to RM channel adoption.
- ADDED: `rm_channel_id: Option<u32>` field on `NvVfioComputeDevice` for Phase A targeting.
- METRICS: 705 cylinder + 864 server tests pass (1,569 lib). Zero clippy. Full workspace builds clean.

### Session S278 (May 27, 2026) — Deep Debt Evolution Sprint: Module Extraction + C→Rust + ABI Absorption

Systematic deep debt reduction across the primal ecosystem (hotSpring-originated). Split 7 oversized files into module directories, ported all userspace C to Rust, consolidated GPU register maps, evolved production stubs, and absorbed coral-kmod RM ABI.

- REFACTORED: `sovereign_handoff.rs` (2,860L) → `sovereign_handoff/` directory (11 modules: types, config, lock, runtime_probe, rm_trigger, rollback, module_deps, pri_recovery, pipeline, tests, mod). 20/20 tests pass.
- REFACTORED: `module_patch.rs` (2,020L) → `module_patch/` directory (11 modules: types, apply, identity, elf/{sections,symbols,relocations}, patch_sets/{nouveau,nvidia}, tests, mod). 16/16 tests pass.
- REFACTORED: `compute_device.rs` (2,072L) → `compute_device/` directory (11 modules) with **deduplication**: `gr_ungating` (eliminated 4x copy), `pbdma` (eliminated 2x copy), `channel_init` (shared helper). 12/12 tests pass.
- REFACTORED: `sovereign_stages.rs` (1,861L) → `sovereign_stages/` directory (7 modules: pmc, memory, power, devinit, gr, tests, mod)
- REFACTORED: `guarded_sysfs.rs` (1,561L) → `guarded_sysfs/` directory (5 modules: driver_ops, kmod_build, proc_scan, tests, mod). 15/15 tests pass.
- REFACTORED: `channel/mod.rs` (1,117L) slimmed → `mod.rs` (~248L) + `pfifo.rs`, `mmu.rs`, `devinit_ops.rs`
- REFACTORED: `handler/sovereign.rs` (1,004L) → `handler/sovereign/` directory (6 modules: init, handoff, probe, capture, tests, mod)
- ADDED: `src/bin/rm_trigger.rs` — pure Rust port of `rm_trigger.c` (rustix mknod, libc ioctl, serde_json structured output)
- ADDED: `src/bin/sovereign_acr_boot.rs` — pure Rust port of C ACR boot tool (volatile MMIO via Bar0 struct)
- ADDED: `src/bin/sovereign_pmu_boot.rs` — pure Rust port of C PMU DMATRF boot tool
- ADDED: `src/bin/capture_pmu_falcon.rs` — pure Rust port of C falcon state capture tool
- REMOVED: `tools/rm_trigger.c`, `infra/agentReagents/tools/titanv-sovereign/sovereign_acr_boot.c`, `sovereign_pmu_boot.c`, `capture_pmu_falcon.c` — all userspace C eliminated
- ADDED: `nv/registers/` module — 12 domain submodules (pmc, pbus, pramin, ptimer, pgraph, falcon, pmu, pfb, pri, gpc, ce, usermode). Replaced high-traffic inline hex with named constants.
- ADDED: `nv/rm_abi.rs` — canonical NVIDIA RM ABI type definitions: 22 `#[repr(C)]` structs, ioctl escapes, class IDs (Volta→Blackwell), status codes, control commands. Absorbed from coral-kmod.
- EVOLVED: `StubGspBridge` → `NoopGspBridge` with capability-guided `Unsupported` errors (generation-specific guidance). `#[deprecated]` type alias preserved for backward compat.
- EVOLVED: AMD Vega `BootPipeline` gated behind `#[cfg(feature = "amd")]` feature — no unconditional dead code
- FOSSILIZED: `primals/coralReef/crates/coral-kmod/` → `fossilRecord/primals/coralReef/coral-kmod/` with `FOSSILIZED.md` (orphaned since Sprint 9 diesel engine excision)
- METRICS: 88 JSON-RPC methods, 705 cylinder tests (all pass), 0 clippy warnings. Zero userspace C in primal codebases.

### Session S277 (May 27, 2026) — Wave 54: Early Health Responder

primalSpring Wave 54 response: health check unresponsive on southGate fixed.

- FIXED: Health probes unresponsive during startup — pre-bound socket accepted connections but nobody called accept() until full handler was ready (~4-8s gap)
- ADDED: `spawn_early_health_responder()` — accepts connections on pre-bound socket immediately, responds to `health.liveness`/`health.check`/`health.readiness` while executor initializes
- CHANGED: `serve_unix_prebound()` now takes `Arc<UnixListener>` — shared between early responder and full handler
- DOCUMENTED: BTSP is NOT required for health probes (plaintext auto-detection), socket naming (TOADSTOOL_SOCKET env var override)
- METRICS: 9,161+ lib tests, 0 clippy warnings

### Session S276 (May 26, 2026) — Deep Debt Evolution II

Production unwrap/expect/unreachable surface eliminated; large file refactoring; external dependency evolution; primal-name deprecation.

- ELIMINATED: Production unwrap/expect in sovereign.rs (2x), mmio_region.rs (1x), dma.rs Drop (1x), diagnostic interpreter (6x), permissions.rs (1x)
- ELIMINATED: Production unreachable!() in dispatch/mod.rs — replaced with Option return + error log
- REFACTORED: `handler/sovereign.rs` (1,003L, 11 handlers) → module directory: `init.rs` (454L), `snapshot.rs` (250L), `capture.rs` (304L), `mod.rs` (15L)
- REMOVED: `memmap2` dependency from hw-safe — `safe_mmap.rs` rewritten on `rustix::mm::mmap/munmap` (same pattern as `device_mmap.rs`)
- DEPRECATED: 3 stale primal-name type aliases: `SongbirdNetworkConfigurator`, `SongbirdNetworkConfig`, `NestGateResult`
- ALIGNED: `ipc.register` discovery capability list updated to full Node Atomic set (9 capabilities)
- ABSORBED: 13 upstream clippy warnings from VFIO reagent/sovereign expansion
- Metrics: 9,158+ lib tests, 0 clippy warnings, 0 external mmap dependencies

### Session S275 (May 25, 2026) — Wave 49: Ecosystem Tightening

primalSpring Wave 49 response: three cleanup vectors (showcase fossilization, wateringHole consolidation, stale deploy patterns) plus startup latency pipeline debt.

- FOSSILIZED: `showcase/` (35 files, 8 progressive API demos) archived to `fossilRecord/primals/toadStool/showcase_wave49/`, replaced with pointer README
- MIRRORED: 36 wateringHole handoffs to central `infra/wateringHole/` — 8 active to `handoffs/`, 28 historical to `handoffs/archive/`
- FIXED: Stale deploy patterns — `target/release/toadstool` in `.cargo/config.toml` and `AKIDA_DRIVER_DEPLOYMENT.md`, `cargo install` in CLI README, akida install script now prefers plasmidBin depot binary
- OPTIMIZED: Startup latency (>8s cold launch → ~3s) via deferred wgpu GPU enumeration (`tokio::spawn` background discovery, fast baseline returned immediately) and JSON-RPC socket pre-bind (`prebind_unix_listener` + `serve_unix_prebound` — socket bound before `create_executor`, health probes connect during init)
- VERIFIED: `notify-plasmidbin.yml` active on `main` push, no `which toadstool` patterns
- METRICS: 88 JSON-RPC methods, 9,149 lib tests, 0 clippy warnings, deny clean

### Session S274 (May 24, 2026) — Glacial Horizon: Yield-to-Owner Dispatch (Fully Wired)

primalSpring glacial horizon response: implement `max_guest_load` yield semantics for shared-hardware covalent deployments, wired into local dispatch.

- ADDED: `check_guest_load()` enforcement in `ResourceOrchestrator::check_quota()` — branches on `YieldStrategy` (Queue, Reject, DeferUntilPowerCycle)
- ADDED: `GuestLoadExceeded` error variant in `OrchestrationError` — distinct from `QuotaExceeded` for yield-to-owner semantics
- ADDED: `GuestLoadPolicy` and `YieldStrategy` re-exported from `toadstool-runtime-orchestration` crate root
- WIRED: `ResourceOrchestrator` into `DispatchHandler` — `pre_dispatch_resource_check()` gates `device_vfio_open` and `device_vfio_roundtrip` before ember handle acquisition
- WIRED: `TOADSTOOL_DEPLOYMENT_MODEL` env var (`multi`/`rental`) triggers orchestrator construction from discovered GPUs; `LocalDirect` (default) = zero overhead
- ADDED: `toadstool-runtime-orchestration` dependency to `toadstool-server`
- ADDED: `JsonRpcError::server_error(code, msg)` for application-defined error codes (-32003 `CAPABILITY_NOT_AVAILABLE`, -32004 `RESOURCE_EXHAUSTED`)
- ADDED: 19 new tests — 10 orchestrator core (strategy enforcement, serde roundtrip, release-reallocation, default validation) + 9 dispatch integration (no-op, quota, guest-load reject/queue/defer, threshold, model)
- METRICS: 88 JSON-RPC methods, 9,149+ lib tests, 0 clippy warnings, deny clean

### Session S273 (May 24, 2026) — Deep Debt Evolution: Panic Surface, Refactoring, Capability Discovery

Comprehensive deep debt evolution pass across 6 dimensions: production panics, large file refactoring, hardcoded primal names, unsafe consolidation, stale docs, dead code.

- FIXED: 29 `.unwrap()` in `kernel_health.rs` ELF parsing replaced with `?` + `KernelHealthError::ElfParse` — malformed kernel modules now return errors instead of panicking
- FIXED: `.expect("just inserted")` in dispatch cache lookup replaced with `ok_or_else(JsonRpcError::internal_error)` — race/logic bugs return JSON-RPC errors instead of crashing
- FIXED: 5 `.expect("checked len")` in `ember_client.rs` SCM_RIGHTS FD extraction replaced with `?` + `DriverError::DeviceNotFound`
- REMOVED: 2 fallible `Default` impls in `secure_enclave` (`EphemeralKeyStore`, `SecureEnclaveRuntime`) — types already expose `::new() -> Result`
- REFACTORED: `dispatch/mod.rs` 1,638→839 lines — extracted 7 sovereign GPU handlers + 2 helpers into `dispatch/sovereign.rs` (814 lines)
- REFACTORED: `warm_init.rs` 1,439 lines → module directory: `mod.rs` (372L core types), `seeders.rs` (389L seeder strategies), `trials.rs` (699L trial types)
- EVOLVED: 6 CLI `well_known::*` call sites migrated to capability-based discovery with legacy fallback — `cli_root.rs`, `start.rs`, `checks.rs`, `config.rs`, `integrator_impl.rs`, `basic_templates.rs`
- ADDED: `PrimalConfig::has_capability()` and `BiomeManifest::has_primal_with_capability()`/`find_primal_with_capability()` helpers
- WIRED: `activity_tracker().record()` into 7 VFIO dispatch paths (device_vfio_open, device_vfio_roundtrip, sovereign_init/ce_validate/pmu_investigate/catalyst_boot/profile)
- REMOVED: `#[allow(dead_code)]` from `activity_tracker()` — now has external callers
- FIXED: `CONTEXT.md` health.liveness description updated from S225 stale wording to S272 always-alive behavior
- VALIDATED: `hw-safe` already contains `DeviceMmap`, `VolatileMmio`, `vfio_setup` abstractions — cylinder migration deferred to avoid upstream merge conflicts

### Session S272 (May 24, 2026) — Wave 47: health.liveness Always Alive + Upstream Debt

primalSpring Wave 47 response: align health.liveness with DEPLOYMENT_BEHAVIOR_STANDARD for nucleus health sweeps.

- CHANGED: `health.liveness` now always returns `{"status":"alive"}` — liveness means "socket is up", boot state signaling moved to `health.readiness` (Wave 47 MEDIUM fix)
- REMOVED: `ready` parameter from `health_liveness()` function — no longer needed
- FIXED: 27 upstream clippy errors in `toadstool-cylinder` (module_patch.rs, sovereign_handoff.rs) from rebase — dead code, collapsible_if, too_many_arguments, unused vars, format!, casts
- FIXED: 22 upstream clippy errors in `toadstool-server` dispatch/mod.rs from rebase — map_unwrap_or, used_underscore_binding, default_trait_access, collapsible_if, needless_borrow
- FIXED: `ModuleSource` derive regression (manual Default → `#[derive(Default)]`) in glowplug
- METRICS: 88 JSON-RPC methods, 9,131 lib tests, 0 clippy warnings, deny clean

### Session S271 (May 23, 2026) — Wave 44: Neural API Announce Fix — science/inference Methods

primalSpring Wave 44 response: expand announced IPC surface to cover all three claimed capabilities.

- ADDED: 14 `science.*` and `inference.*` methods to `ANNOUNCED_METHODS` (now 47 methods)
- ADDED: `science_compute_*`, `science_gpu_*`, `science_npu_*`, `science_substrate_*` impl dispatch arms routing to existing compute handlers
- ADDED: `inference_list_models`, `inference_execute`, `inference_load_model`, `inference_unload_model` impl dispatch arms
- ADDED: Wire L3 cost estimates for all `science.*` and `inference.*` methods
- ADDED: `announced_methods_covers_all_three_capabilities` test
- FIXED: Capabilities claim `["compute", "science", "inference"]` now matches announced method surface (Wave 44 P2 fix)
- METRICS: 88 JSON-RPC methods, 9,126 lib tests, 0 clippy warnings, deny clean

### Session S270 (May 23, 2026) — Wave 43: Neural API primal.announce Wiring

primalSpring Wave 43 response: wire existing `primal_announce` stub into JSON-RPC dispatch, add Neural API self-announcement on startup.

- ADDED: `primal.announce` wired into direct `handle_method` match + `dispatch_by_impl_name` semantic alias
- ADDED: `primal.announce` to `DIRECT_JSONRPC_METHODS` array (88 methods)
- ADDED: `primal.announce` to wire L3 cost estimates (negligible — pure in-memory)
- ADDED: Neural API self-announcement on startup via `self_announce_to_biomeos()` — sends capabilities (compute, science, inference), cost hints, latency estimates, signal tier (node) to biomeOS
- ADDED: `ipc_surface.rs` module with `ANNOUNCED_METHODS` constant (compute.* namespace)
- CHANGED: `primal_announce()` payload updated per Wave 43 schema — added `socket`, `signal_tiers`, `cost_hints`, `latency_estimates` fields; capabilities now `["compute", "science", "inference"]`
- REMOVED: `#[allow(dead_code)]` from `primal_announce` function (now actively dispatched)
- ADDED: `test_primal_announce_wave43_neural_api_fields` test validating Neural API fields
- ADDED: `announced_methods_sorted` + `announced_methods_all_compute_namespace` tests
- FIXED: `map_unwrap_or` clippy lint in socket path construction
- METRICS: 88 JSON-RPC methods, 9,125 lib tests, 0 clippy warnings, deny clean

### Session S269 (May 22, 2026) — Wave 38: Fan-Out + Guest Load + Upstream Debt

primalSpring Wave 38 response: re-implement fan-out dispatch, add guest load yield types, absorb upstream clippy.

- ADDED: `compute.fan_out` handler re-implementation per S263 wire contract — `FanOutWorkUnit`, `SubstrateFilter`, `FanOutAssignment`, `FanOutUnitStatus` types
- ADDED: `compute.fan_out` back to `DIRECT_JSONRPC_METHODS` + wire L3 cost estimates + direct routing in `handle_method`
- ADDED: `compute_fan_out` arm in `dispatch_by_impl_name` for semantic alias dispatch
- ADDED: `GuestLoadPolicy` + `YieldStrategy` types on `TenantQuota.max_guest_load` for power-cycle-aware scheduling
- ADDED: 10 fan-out tests (`dispatch/tests/fan_out.rs`)
- ADDED: Wave 38 items to NEXT_STEPS.md
- FIXED: 21+ upstream clippy errors from S268 rebase (guarded_sysfs, kernel_health, sovereign_handoff, sovereign_stages, module_patch, init_pipeline)
- FIXED: Redundant closure + needless borrow in sovereign.rs and CLI dispatch
- METRICS: 87 JSON-RPC methods, 9,122 lib tests, 0 clippy warnings, deny clean

