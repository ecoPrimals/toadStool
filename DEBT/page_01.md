# Active Technical Debt Register

**Date**: August 17, 2026 — S383
**Philosophy**: Math is universal, precision is silicon. Workarounds are
short-term solutions that increase debt. We aim to solve deep debt over
iterations, evolving toward vendor-agnostic, capability-based solutions—
with production stubs surfacing typed configuration errors and capability
guidance, and auth policy driven by explicit environment configuration
where applicable.

**S382 (biomeGate Vendor Tool Excision + Test Recovery — Aug 16–17, 2026)**:
GPU detection evolved off `nvidia-smi` / `rocm-smi` / `lspci` onto native
sysfs + procfs. Detection went **1 → 4 GPUs** on biomeGate (`nvidia-smi` sees
only proprietary-driver-bound devices, missing the unbound Titan V and both
`vfio-pci` K80 dies). Removed a **phantom GPU**: the Intel path asserted a
hardcoded 2 GB iGPU whenever `/dev/dri` existed — true on any DRM host, and
this machine has no Intel graphics. Removed marketing-string capability
inference (`gpu_name.contains("RTX 40")` → `"8.9"`), which returned `"Unknown"`
for every GPU on this gate. Fixed `nvidia-smi -i <our enumeration index>` in
`capabilities/gpu.rs` — our counter is all-vendor directory order, nvidia-smi's
is NVIDIA-only in its own order; they diverge silently, attributing memory to
the wrong GPU or returning nothing. Now addressed by PCI bus ID.
New `pci_discovery::scan_accelerators` in cylinder pairs **cached sysfs
identity** (survives a device going silent) with a **live config-space liveness
probe**, so a wedged GPU reports as "Tesla K80 at 0000:4b:00.0, not responding"
rather than being class-filtered into nonexistence. `Liveness::Unknown` is
explicitly not usable. VRAM is reported only where the kernel publishes it;
BAR1 aperture deliberately **not** substituted (12 GB K80 die presents a 16 GiB
BAR). **21 test files unblocked** from the build (awaited-sync calls, missing
`hardening`/`legacy-*` feature gates, `tokio`/`std` `RwLock` drift) — of the 623
test functions in them, **113 now run** and **510 compile-skip** because their
features are not default and nothing enables them; `npu_dispatch_coverage_tests` disabled itself
with `#![cfg(all())]`, which is vacuously *true*. Two real bugs surfaced by that
recovery: intrusion-detection ban expiry timed with `std::time::Instant` under a
paused tokio clock (never expired), and a BYOB test asserting a config error it
could not reach on a host without Docker.
See `wateringHole/handoffs/BIOMEGATE_VENDOR_TOOL_EXCISION_AAR_AUG17_2026.md`.

**S381 (strandGate Deep Debt + Overstep Cleanup — Aug 13, 2026)**:
`hw-safe/platform_backends.rs` (805L) smart-refactored into 7 focused modules
(memory, event, device_io, system, isolation, ipc, kmod). `akida-driver/capabilities.rs`
(813→760L) DRY'd: duplicated hwmon walk → `read_hwmon_sensor<T>` generic, `query()`
delegates to `from_sysfs()`. Inter-primal overstep: `coral_client` → `shader_service`
across 8 dispatch handler files. Legacy test renames: `nestgate_*` → `storage_*`,
`beardog_*` → `protocol_*` (git mv, history preserved). Hardcoded paths evolved:
script BDFs → `${AMD_BDF:-...}` env vars, akida module path → `AKIDA_MODULE_PATH` env.
String param modernization: `EcosystemMessage`, `SelfIdentity::with_network`,
`ToadStoolIdentity::add_metadata`, `ServiceEndpoint::with_capabilities` → `impl Into<String>` /
`impl IntoIterator`. Orphaned `runtime/edge` documented with `DEPRECATED.md`.
Deprecated legacy env constants audited — correctly used as migration fallback chains.

**S380 (eastGate G72 Tier 2 — Aug 11–12, 2026)**: wgpu 22→28 (MSRV 1.85→1.92),
**P1 fix: `vulkan-portability`→`vulkan`** (wgpu 28 feature semantic change; musl
depot crash on southGate canary — `catch_unwind` useless with `panic = "abort"`),
**P1 refined: musl GPU ban → runtime Vulkan loader probe** (blanket
`#[cfg(target_env = "musl")]` replaced with `vulkan_loader_available()` runtime
dlopen check; allows dynamic musl + GPU; removes dead `catch_unwind`),
axum fully excised from dependency tree (BYOB → UDS JSON-RPC), darwin/graftGate
cfg fix (unix→linux for silicon_registry), mdns feature-gating fix, lock-poisoning
alignment (security/monitoring + runtime/adaptive → server pattern). Deep debt
audit clean: no tokio::fs, no extern crate, edition 2024 unified, zero non-comment
axum references, all `#[allow(dead_code)]` are platform-conditional.

**S379 (strandGate G72 Dependency Pandemic Tier 1 — Aug 10, 2026)**: G72 exemplar sprint.
tokio `["full"]` trimmed from examples. tokio `signal` scoped to CLI+server only (workspace
7→6 features). tokio::fs fully eliminated from workspace (28 files migrated to std::fs). 7
dead deps removed (http-body-util, criterion, uuid, env_logger, test-log, tempfile). 6 deps
promoted to workspace (bytemuck aligned 1→1.14, zeroize, wasmi, blake3, anyhow, mdns-sd).
WASM workload conversion wired. Runtime hint inference. ~1,750 LOC excised (display.rs,
discovery.rs, 3 stale test files). component-model feature removed. Doc metrics corrected
(test count, unsafe count, forbid count, ffi_loader refs).

**S378 (strandGate Tokio Vestigial Segmentation — Aug 10, 2026)**: ~35k LOC of
vestigial code feature-gated behind non-default features (`legacy-cloud`,
`legacy-security`, `legacy-scheduler`, `legacy-protocol-client`,
`legacy-security-client`, `hardening`, `background-monitors`, `cli-monitoring`,
`network-scan`). These modules reimplemented functionality now owned by Tower
Atomic primals (songBird, bearDog, cellMembrane) and biomeOS. Default-build tokio
surface reduced from ~118 to ~65 production files (45% reduction).
`tokio::time::Duration`/`Instant` migrated to `std::time` (10 files).
`tokio::sync::RwLock`/`Mutex` migrated to `std::sync` (12+ files including GPU
coordinator, WASM cache, runtime-specialty, auto_config). `runtime/edge` excluded
from workspace (orphaned). Code preserved as fossil record, not deleted. Dead features
excised: `plugin-loading` (C FFI dlopen, ecoBin incompatible, `ffi_loader.rs` deleted),
core `wgpu` (superseded by `runtime/gpu`), `wasm-runtime` (dead probe stub). `vulkano`
dep removed from `runtime/gpu` (dead weight). NPU/Akida features made honest (empty
`akida` removed, CLI `npu` documented as needing last-mile adapter). Stale metadata
corrected (`networking` comment, `runtime/wasm` description, `binary-transport` docs).

**S377 (strandGate NUCLEUS Manifest Convergence — Aug 10, 2026)**: BiomeManifest
struct convergence: 5→2. Three divergent `BiomeManifest` definitions
(integration-primals `integration_manifest.rs`, integration-primals
`manifest/biome.rs`, biomeOS integration `types/manifest.rs`) replaced with
re-exports of canonical `toadstool_core::manifest::BiomeManifest`. Only canonical
source of truth + CLI bridge remain. `PrimalConfig::from_manifest()` bridge added
for integration trait boundary. Wave 157g HIGH priority item RESOLVED.

**S376 (strandGate Tokio Blast Radius Reduction — Aug 10, 2026)**: Tokio blast
radius reduced from workspace-wide unconditional to deployment-layer-only.
`tokio::fs` eliminated (37 files → `std::fs`). `tokio::process` eliminated
(15 files → `std::process`). `tokio::sync::RwLock` reduced from ~99 to ~20 files
(irreducible async contexts). 7 more crates feature-gated (31→38/48 WASM).
Workspace tokio features trimmed from 9 to 7. 30+ functions made sync. Native-only
crates reduced from 17 to 10.

**S375 (strandGate NUCLEUS Composition — Aug 10, 2026)**: WASM push 26→31/48 (5 crates feature-gated). Canonical `BiomeManifest` in `toadstool-core`. CLI manifest wiring. Gossip events spec.

**S374 (strandGate Tokio Deep Debt — Aug 9-10, 2026)**: Tokio made optional via
`runtime` feature gate in `crates/core/toadstool/`. 26/48 crates now compile on
`wasm32-unknown-unknown`. 34+ files migrated from `tokio::sync::RwLock` to
`std::sync::RwLock`. 20+ needlessly-async functions converted to sync. 2 biomeos
inmemory backends migrated `tokio::sync::Mutex` → `std::sync::Mutex`. Node Atomic
AAR: silicon discovery via coralReef IPC. All tests pass.

**S373 (strandGate Deep Debt — Aug 9, 2026)**: Large file smart decomposition
(platform_backends, capabilities, vfio). Hardcoding → runtime discovery. Zero
`missing_docs` warnings. 0 files >800L.

**S366-S372 (strandGate G68 Cross-Arch + Vertebrate — Aug 7-9, 2026)**: 16/16 native
cross-arch targets (S369). 126/126 JSON-RPC self-audit (S372). Types extraction to
`toadstool-core` (S372). WASM Tier 3 initial (S370-S371: 24/48).

**S365 (strandGate G68 Complete — Aug 7-8, 2026)**: All `rustix::` syscall imports
now confined exclusively to `toadstool-hw-safe`. 30+ files migrated across 9 crates.
20+ new hw-safe APIs cover every Linux syscall pattern. Platform isolation is complete:
new architectures implement hw-safe backends, no consumer crate modification needed.
G68 violations: 0 (was 25+).

**S355 (eastGate Deep Debt — Aug 6, 2026)**: 3 hardcoded primal name violations
replaced with capability-based strings (songBird→coordination.webhook.export,
petalTongue→hardware transport, biomeOS tower→coordination.discover). `tarpc_socket_name`
added to `primal.announce` (C2 parity with `identity.get`). `InMemoryBackend` module
gated behind `cfg(test)`. `get_device_usage()` evolved from fake zeros to `not_supported`.
Dead `validate_and_optimize` deleted. 9,008 tests, 0 failures.

**S352-S354 (eastGate — Aug 4-5, 2026)**: Socket permissions 0o660 (B1/B2). C5 workspace
build blocker (neuromorphic exclusion). C2 dual-socket naming (`compute.tarpc.sock`).
8 orphan files deleted (1,382 lines).

**S351 (eastGate Dead Dependency Elimination — Aug 3, 2026)**: 48 dead dependency declarations removed across 21 crates. External deps reduced 47→39 (17%). Notable: void, telnet, rexpect, nb, ebcdic, ash, flate2, tar, sha2, cortex-m, embedded-hal eliminated. Cascading toadstool/npu feature fixed. cargo-machete clean. All quality gates green.

**S347 (strandGate Windows Cross-Compile Fix — Wave 155j P1)**:
`toadstool-runtime-gpu` moved from `[target.'cfg(target_os = "linux")'.dependencies]`
to general `[dependencies]` as an optional dep tied to the `gpu-discovery` feature.
`RuntimeEngineDispatch::Gpu` variant cfg-gated to `all(target_os = "linux", feature
= "gpu-discovery")`. `cargo check -p toadstool-cli --target x86_64-pc-windows-msvc`
now passes. Unblocks `toadstool.exe` in sporeGate Windows depot pipeline.

**S346 (strandGate Deep Debt Evolution Sprint — Wave 155i)**:
Security fail-closed: macOS/Windows sandbox apply/remove/monitor return
`PlatformNotSupported` / `not_supported` errors instead of faking success.
PKI auth/authz fallback now requires explicit `TOADSTOOL_STANDALONE=1`.
Entropy: `getrandom` replaces timestamp-based seed. Silent stubs evolved:
BLE deploy → `not_supported`; migration verify → `NotImplemented`.
Unsafe containment: `madvise_dontdump`, DRM ioctl, systemd fd adoption,
SPIR-V shader creation all moved into designated containment crates
(hw-safe, runtime/gpu). 75 rustdoc warnings fixed (cylinder bit-field
notation, unresolved links across 10 crates). 27 crates migrated to
`version.workspace = true`. Magic numbers extracted. Hardcoded
`/run/toadstool` replaced with `get_runtime_dir()`. `duration_suboptimal_units`
phantom lint removed from workspace config. All quality gates green.

**S344 (strandGate Deep Debt Evolution — Wave 155f)**:
deny.toml expanded from 8 → 19+ bans (Pure Rust Crypto Purity Standard
alignment). Crypto encryption evolved to best-effort (dispatch proceeds
unencrypted when Tower unavailable / FAMILY_ID unset). 3 clippy
`assigning_clones` fixed in distributed discovery crates. Overstep
reduced: `toadstool-display` + `akida-driver` feature-gated off default
build. `UniversalKernelCompiler` renamed → `KernelStringOptimizer`
(clarified architectural boundary). Socket fallbacks centralized via
`get_socket_path_for_capability()` (eliminated inline hardcoded paths).
Production stubs evolved: bluetooth connect/disconnect/execute → proper
`not_supported` errors; macOS sandbox → `PlatformNotSupported`; webhook
export → `not_supported` (needs songBird IPC). `discover_nodes` error
propagation (RPC failures no longer silently swallowed). Migration CLI
gated behind `migration-preview` feature. TCP riboCipher unhandled signal
bytes now logged. Cylinder MMIO consolidated through hw-safe containment
zone (mmio.rs deleted, rm_trigger migrated to Bar0). SAFETY comment
normalization (`// Safe:` → `// SAFETY:`). 23,332 workspace tests, 0
failures.

**S343 (Cross-Platform GPU Pipeline: System Queries → Dispatch)**:
`gpu_system.rs` query functions evolved from stubs/placeholders to real wgpu adapter enumeration. `nvidia-smi` memory query ungated (cross-platform). Backend detection probes actual DLLs/frameworks instead of hardcoding. `dispatch/capabilities.rs` falls back to wgpu when sysmon empty — adds `wgpu_gpus` array and dynamic `dispatch_modes`. 9,232 lib tests.

**S342 (Cross-Platform GPU Discovery + Unsafe SAFETY Docs)**:
wgpu adapter enumeration wired into `capabilities/gpu.rs` as cross-platform GPU fallback (Windows DX12/Vulkan, macOS Metal). Doctor `check_gpu_available` no longer false-positive on non-Linux. 5 unsafe MMIO operations in rm_trigger/pmc.rs given individual `// SAFETY:` comments. 2 `#[allow]` → `#[expect]` with reasons. 9,232 lib tests.

**S341 (Hardcoded Economics + Silent Fallback Elimination)**:
Migration planner `evaluate_migration_targets` now queries `CloudProvider::estimate_cost()` and `capabilities()` instead of hardcoded `$5/hr` and `us-west-1`. Security discovery `unwrap_or_else(127.0.0.1:8081)` → parse error logging + empty result. `StorageConfig::default()` magic `8082` → `discovery_ports::DEFAULT_STORAGE_PORT`. 9,232 lib tests.

**S340 (Stale Refs + Dead Legacy Types + Fmt Normalization)**:
Cross-references to deleted `PRIMAL_CAPABILITY_SYSTEM.md` updated to wateringHole standard. Dead `ConnectionStatus` variants and `_auth_token` field removed from legacy integrator. `cargo fmt` normalization after S339 bulk sed.

**S339 (Rust 1.96 Clippy Sweep + Dead Feature Removal)**:
Rust 1.96 lint resolution across 251 files (MSRV-safe: `duration_suboptimal_units` allowed workspace-wide, `map_unwrap_or` → `is_ok_and`, `used_underscore_binding`, `suboptimal_flops` → `mul_add`). Dead features removed from specialty/examples/sandbox Cargo.toml. 9,252 lib tests.

**S338 (Structural Splits: rm_object_tree, pmu_investigate, opcodes)**:
3 largest remaining production files split into modular architectures. All `// Pending:` markers verified as legitimate active blockers.

**S337 (Hot-Path Cow<str> + Structural Splits: warm.rs, operations.rs)**:
`detect_dispatch_mode` returns `Cow<'a, str>` eliminating per-submit heap allocations. 2 large files split.

**S336 (security_impl Migration + Dead Channels Removal + Test Extraction Wave 6)**:
security_impl migrated to crypto_integration (#![expect(deprecated)] removed), dead channels feature removed (12 cfg blocks), test extraction wave 6 (2 files, -173L).

**S288 (Deep Debt VIII: Panic Elimination + Naming + Feature Gates + Safety Docs)**:
Comprehensive deep debt pass. Evolved Akida MMIO to error-returning APIs
(deprecated panicking wrappers), fixed cpu_resource degraded pool and
rm_trigger binary unwraps. Removed BearDog*/SongBird type aliases (callers
migrated to capability names). Feature-gated modbus dep. Added // SAFETY:
to all Ioctl::output_from_ptr boilerplate. Zero production >800L files.
Zero P0 panic paths. All tests pass, clippy clean.

**S287 (S286 Consolidation + Telemetry Consumer + Trust Tests)**:
Post-push consolidation. Fixed verify_trust verified semantics (BTSP+
only), ownership lifecycle (revert_to_local_owner on gate.remove / is_owner
false), auth.peer_info trust fields, local_gate_id alignment. Added
to_feature_vector() for barraCuda consumption (FNV-1a hashed strings →
f64). 27 targeted tests pass. Workspace clippy clean.

**S286 (Cross-Gate Trust Verification + Dispatch Telemetry + Yield Audit)**:
Implemented Dark Forest Invariant 3 (Provenance) via `dispatch.verify_trust`
RPC and `CallerContext` evolution (gate_id + trust_level). Added 36-dim
`DispatchTelemetryRecord` schema for barraCuda ml.mlp_train. Audited and
fixed yield-to-owner: owner gate bypasses guest load limits, `GateGpuInfo`
tracks ownership, `GateOwnership` shared state + env override. Cross-gate
forwarding injects source gate provenance. All tests pass, clippy clean.

**S285 (Deep Debt Evolution VII: Security Migration + Stub Evolution)**:
Migrated server JSON-RPC crypto off deprecated `distributed::security` to
`crypto_integration` (zero deprecated security callers in production).
Evolved all production Noop/Stub sentinels (NoopCryptoProvider,
StubRuntimeEngine) to return typed errors instead of silent success.
Replaced hardcoded "toadstool" literals with PRIMAL_NAME constant.
Removed ~100L dead code (catalyst_watchdog, module_patch, driver_ops).
Evolved last 3 production `expect()` to safe pattern matches. Removed
`embedded-placeholder-impls` from specialty default features. All tests
pass, full workspace clippy clean.

**S284 (Deep Debt Evolution VI: Large File Splits + Deprecated Cleanup)**:
Refactored all 3 remaining >800L production files by concern (sovereign_init
991→7 modules, open_vfio 949→6 modules, experiment 911→5 modules). Eliminated
last 2 production library panics (kernel_sentinel, visualization_client).
Removed dead deprecated symbols (BearDogBackend, 6 legacy capability helpers,
3 ecosystem methods). Tightened 30 LEGACY_* deprecation annotations. Fixed 33
server clippy warnings + test compilation errors. All tests pass, full
workspace clippy -D warnings clean.

**S282 (Deep Debt Evolution V: Complete Unsafe Hardening + Env Centralization)**:
Closed all 28 unsafe SAFETY documentation gaps (12 files). Evolved 4
production panic paths to Result propagation (watchdog, Akida MMIO, Rayon
pool, unified buffer). Migrated remaining 110 raw env::var sites to
socket_env constants across 46 files (+56 new constants). Fixed 8
pre-existing clippy errors in cylinder lib + 13 in server. Evolved
`PatchStrategy::from_str` to idiomatic `impl FromStr`. Migrated last
`libc::mmap`/`munmap` to `rustix::mm`. Zero libc, zero unsafe without
SAFETY, zero production panics in lib, ~97% env centralized, 178 lib
tests, zero clippy across full workspace.

### S283 — Deep Debt Evolution Pass (Jun 2, 2026)

**Large file refactoring (>800L):**
- `pmu_investigate.rs` (1035L) → `pmu_investigate/mod.rs` + `phase_c.rs`
- `handler/mod.rs` (984L) → extracted `ember.rs` (984→688L)
- `kmod_build.rs` (898L) → `kmod_build/mod.rs` + `build.rs` + `load.rs`
- `kernel_health.rs` (868L) → 6 submodules (paths/elf/autoconf/probe/reference/repair)
- `nv_gsp_bridge.rs` (835L) → `nv_gsp_bridge/mod.rs` + `boot.rs` + `bridge_impl.rs`
- `sovereign_stages/mod.rs` (936L) → extracted `experiment.rs`

**Production mock isolation:**
- `server/mocks.rs`, `test_doubles.rs`, `cloud/test_mocks.rs`, `mock_primal.rs` → `#[cfg(test)]`

**Deprecated alias removal:**
- `StubGspBridge` type alias: removed (zero callers)
- `NestGateResult` type alias: removed → `StorageServiceResult`
- `NestGateMount` re-export: removed → `StorageMount`
- `initialize_nestgate_connection`, `with_squirrel`, `initialize_squirrel_connection`: removed
- `CORALREEF_*` env fallbacks (6 constants): fully removed from `socket_env.rs` + all fallback chains

**Capability evolution:**
- `bear_dog/` module → `security_client/` (capability-based naming)
- `CapabilityDomain::from_label` → resolves via capability constants, not primal strings
- `visualization_client.rs` → capability-based shader discovery
- `ipc_watch.rs` → `discovery_available` (was `songbird_available`)
- Serde alias deprecation documented in network/zero-config/DNS types

**Unsafe evolution:**
- MMIO in `capture.rs`, `nouveau_oracle.rs` → `DeviceMmap` + `MmioRegion` hw-safe types
- `ffi_loader.rs` → all unsafe centralized in helpers with SAFETY docs

**Env centralization (~97% → ~98%):**
- +15 `socket_env` constants (network config, capability ports, hardware paths)
- `ports.rs` unified capability port resolution

**Unwrap evolution:**
- 167 bare `.unwrap()` → 0 across 7 production-adjacent files
- Tests evolved to `-> ToadStoolResult<()>` + `?` pattern

**S281 (Deep Debt Evolution IV: libc Elimination + Workspace Consolidation)**:
Eliminated `libc` dependency from cylinder — last direct C binding on core
hardware path. `rm_trigger` evolved to `rustix::ioctl` with typed `RmIoctl`
adapter. Fixed P0 production panic in `bar_cartography.rs`. Added SAFETY
comments to all 3 diagnostic bins. Consolidated `rustix` to workspace dep
across 10 crates. Expanded `socket_env.rs` with +33 constants; migrated 47
more raw env sites (64%→76% centralized). Zero libc in workspace. 9,156
lib tests, zero clippy.

**S280 (Wave 59 Env Centralization + Clippy Allow Evolution)**:
primalSpring Wave 59 response. Deleted orphan `env_overrides.rs` (342L
dead code). Expanded `socket_env.rs` with +73 env var name constants
(POSIX/XDG, systemd, domain discovery, crypto keys, cylinder/ember,
DNS/server config, CORALREEF_* aliases — removed S283). Migrated 117 raw
`std::env::var("...")` sites → `socket_env::` constants across 30 files
(43%→64% centralized). Fixed 5 P0 bare `#[allow(clippy::)]`: 2
`collapsible_str_replace` fixed at source, 3 missing reasons added.
All 13 remaining `#[allow(clippy::)]` have `reason =`. 258 env reads
via constants, 148 raw remaining (deployment infra / CLI defaults).
Zero clippy, all lib tests pass.

**S279 (Deep Debt Evolution III: Panic Path Elimination + Capability Hardening)**:
Eliminated all remaining P0/P1 production panic paths: 4 P0 unwraps in
sovereign handoff/CE validation hot paths, 8 ELF parsing unwraps, 3
reagent file_name unwraps, signal handler expects, network config parse
expect, module_patch offset unwrap. Deprecated legacy capability→primal
name roundtrip helpers (`get_capability_to_legacy_map`,
`capabilities_to_dependencies`). Documented `get_platform_status` as
intentional design. Verified all SAFETY comments. 9,156+ lib tests,
zero clippy, zero production panics.

**S279 (Exp 229: Catalyst Channel — RM Compute Channel Before Warm Swap)**:
Extended `rm_trigger` to 16-step Volta RM channel recipe (--channel mode).
`RmChannelEvidence` struct + PCCSR scan in catalyst_capture. Phase A/B
fallback in `open_vfio.rs` — tries sovereign channel first, falls back to
RM channel adoption. `VfioChannel::adopt_existing()` + `adopt_rm_channel()`
added. Pending: hardware validation (GPUs clean post-reboot, awaiting run).

**S278 (Deep Debt Evolution Sprint: Module Extraction + C→Rust + ABI Absorption)**:
Split 7 oversized files (sovereign_handoff 2,860L, module_patch 2,020L,
compute_device 2,072L, sovereign_stages 1,861L, guarded_sysfs 1,561L,
channel/mod.rs 1,117L, handler/sovereign 1,004L) into focused module
directories. Deduplicated gr_ungating (4x→1x) and pbdma discovery (2x→1x)
in compute_device. Ported all 4 userspace C tools to Rust bins (rm_trigger,
sovereign_acr_boot, sovereign_pmu_boot, capture_pmu_falcon). Created
`nv/registers/` (12 domain submodules) consolidating ~200 inline hex
register constants. Created `nv/rm_abi.rs` — canonical NVIDIA RM ABI types
absorbed from coral-kmod (22 repr(C) structs, class IDs Volta→Blackwell).
Evolved `StubGspBridge` → `NoopGspBridge` with capability guidance. Gated
AMD Vega behind `#[cfg(feature = "amd")]`. Fossilized coral-kmod to
fossilRecord/. 705 cylinder tests pass. Zero userspace C. Zero clippy.

**S277 (Wave 54: Early Health Responder)**:
Health check unresponsive on southGate NUCLEUS — pre-bound socket accepted
connections but accept loop didn't start until full handler was ready (~4-8s).
Added `spawn_early_health_responder()` that responds to health.liveness/
health.check/health.readiness immediately on the pre-bound socket while
executor initializes. BTSP NOT required for health probes (plaintext
auto-detection). 9,161+ lib tests, 0 clippy.
**S275 (Wave 49: Ecosystem Tightening)**:
Showcase fossilized (35 files → `fossilRecord/primals/toadStool/showcase_wave49/`).
36 wateringHole handoffs mirrored to central (8 active, 28 archived). Stale
deploy patterns fixed: `target/release/toadstool` refs → plasmidBin,
`cargo install` → plasmidBin depot docs, akida install script prefers depot
binary. Startup latency (>8s cold launch) reduced via two optimizations:
deferred wgpu GPU enumeration (1–5s saved — background `tokio::spawn`),
JSON-RPC socket pre-bind before executor creation (health probes connect
during init). `prebind_unix_listener` + `serve_unix_prebound` added.
`notify-plasmidbin.yml` confirmed active. 9,149 lib tests, 0 clippy.

**S274 (Glacial Horizon: Yield-to-Owner Dispatch — FULLY WIRED)**:
`max_guest_load` yield semantics evolved from types-only (S269) to enforced
and wired into production dispatch. `check_guest_load()` in
`ResourceOrchestrator::check_quota()` branches on `YieldStrategy` (Queue,
Reject, DeferUntilPowerCycle). `GuestLoadExceeded` error variant added.
`GuestLoadPolicy` and `YieldStrategy` re-exported from crate root. Server
dispatch wiring complete: `ResourceOrchestrator` field on `DispatchHandler`,
`pre_dispatch_resource_check()` gating `device_vfio_open` and
`device_vfio_roundtrip`, `TOADSTOOL_DEPLOYMENT_MODEL` env (multi/rental)
triggers orchestrator construction from discovered GPUs. `LocalDirect`
(default) = zero overhead (no orchestrator). `JsonRpcError::server_error()`
added for application error codes (-32003 CAPABILITY_NOT_AVAILABLE, -32004
RESOURCE_EXHAUSTED). 19 new tests (10 orchestrator core + 9 dispatch
integration). 9,149+ lib tests, 88 JSON-RPC methods, 0 clippy.

**S273 (Deep Debt Evolution — Panic Surface, Refactoring, Capability Discovery)**:
Production panic surface eliminated: 29 `.unwrap()` in kernel_health.rs ELF
parsing → `?` with `KernelHealthError::ElfParse`; `.expect("just inserted")`
in dispatch cache → `ok_or_else(JsonRpcError::internal_error)`; 5 `.expect("checked
len")` in ember_client.rs → `?` with `DriverError::DeviceNotFound`; 2 fallible
`Default` impls in secure_enclave removed (types already expose `::new() -> Result`).
Large file refactoring: dispatch/mod.rs 1,638→839L (sovereign handlers → dispatch/
sovereign.rs 814L); warm_init.rs 1,439L → module dir (mod.rs 372L + seeders.rs 389L
+ trials.rs 699L). CLI hardcoded primals evolved: 6 `well_known::*` call sites
migrated to capability-based discovery with legacy fallback. `activity_tracker()`
wired into 7 VFIO dispatch paths, `#[allow(dead_code)]` removed. CONTEXT.md
health.liveness updated to S272 behavior. Unsafe consolidation: hw-safe abstractions
validated (DeviceMmap, VolatileMmio, vfio_setup all present); cylinder migration
deferred to avoid upstream merge conflicts.

**S272 (Wave 47: health.liveness Always Alive + Upstream Debt)**:
`health.liveness` now always returns `{"status":"alive"}` — liveness means
the socket is listening. Boot-phase signaling stays in `health.readiness`.
49 upstream clippy errors absorbed (27 cylinder, 22 server dispatch).
9,131 lib tests, 88 JSON-RPC methods, 0 clippy warnings.

**S271 (Wave 44: Neural API Announce Fix — science/inference Methods)**:
`ANNOUNCED_METHODS` expanded from 33 compute-only to 47 methods spanning
compute.*, science.*, inference.* namespaces. All 14 science/inference
semantic impl names wired in `dispatch_by_impl_name` to existing compute
handlers. Wire L3 cost estimates added. Capabilities claim now matches
announced method surface. 9,126 lib tests, 88 JSON-RPC methods, 0 clippy warnings.

**S270 (Wave 43: Neural API primal.announce Wiring)**:
`primal.announce` wired into JSON-RPC dispatch table — direct route,
semantic alias, DIRECT_JSONRPC_METHODS, wire L3 cost. Startup self-
announcement to biomeOS Neural API via `self_announce_to_biomeos()`
with capabilities (compute, science, inference), cost hints, latency
estimates, signal tier (node). `#[allow(dead_code)]` removed.
9,125 lib tests, 88 JSON-RPC methods, 0 clippy warnings.

**S269 (Wave 38: Fan-Out + Guest Load + Upstream Debt)**:
`compute.fan_out` re-implemented from S263 wire contract — handler, types,
10 tests, wire L3, semantic alias dispatch. `GuestLoadPolicy` + `YieldStrategy`
types on `TenantQuota` for flockGate power-cycle-aware scheduling. 21+ upstream
clippy errors absorbed from S268 rebase (guarded_sysfs, kernel_health, sovereign_handoff).
9,122 lib tests, 87 JSON-RPC methods, 0 clippy warnings.

**S266 (Sandbox working_dir Production + Upstream Clippy)**:
`data_dependencies` validation wired into `execute_workload`: file existence
check, optional dep degradation, BLAKE3 integrity verification (pure Rust).
`SandboxSpec.working_directory` consumed in `CrossPlatformSandboxManager::create_sandbox`.
90+ upstream clippy errors fixed across 4 new cylinder modules (ce_validate,
sovereign_tiers, pmu_investigate, pushbuf). Upstream API removals absorbed
(`adopt_anchor_fds`, `skip_cold_memory_training`). Server dispatch lint cleanup.
9,055 lib tests, 0 clippy warnings, deny clean.

**S253 (Phase C Complete + Deep Debt Sweep)**:
`VfioResourceHandle` `Option<i32>` → `OwnedFd` (RAII fd ownership).
SwapOrchestrator quiesce/persist/restore evolved from stubs to real impls.
`toadstool device swap|list|status|warm` CLI (coralctl parity). 5 CORALREEF_*
env vars removed (were deprecated S253; TOADSTOOL_* primaries only; purged S283). Ember
socket naming `coral-ember-*` → `toadstool-ember-*`. `DEFAULT_BIND_ADDR`
aligned to 127.0.0.1. 13 `#[allow(deprecated)]` → `#[expect(deprecated,
reason)]`. Zero `#[allow(deprecated)]` remaining in codebase.
8,827 lib tests, 0 clippy warnings, deny clean.

**S252 (Diesel Engine Migration Batch 1–2 + Deep Debt)**:
`device.swap` + `device.warm_catch` JSON-RPC handlers. 6 MMIO/Falcon RPC
handlers (`mmio.read32/write32/batch/pramin.read32/bar0.probe/falcon.status`).
`SysfsBar0Rw` read-write BAR0 mmap in cylinder. `TOADSTOOL_RUN_DIR` socket
layout. 7 `#[allow(deprecated)]` evolved to `#[expect(deprecated, reason)]`.
Test perf: 5s timeout → 10ms, `OnceLock` capability cache. 74 JSON-RPC methods.
8,827 lib tests, 0 failures, 0 clippy warnings.

**S251 (hotSpring Sovereign Compute Evolution Pass C1–C7)**:
Full buffer lifecycle in local dispatch. `shader.dispatch` Phase D integration.
`ember.reacquire` wired. `device.*` → `ember.*` semantic aliases. Dispatch
capabilities phase B→D. GspBridge boundary documented. 8,809 lib tests.

**S250 (Pass 12-14 + Deep Debt)**:
Phase C Batch 5–7 (VFIO channel, sovereign init/stages, BAR0, GspBridge).
Phase D local dispatch cutover. `toadstool.validate` Tier 2 Science API.
Legacy primal env vars `#[deprecated]`. 520 cylinder tests.

**S249 (Deep Debt: Duration Constants + Deprecated Cleanup)**:
Full-spectrum audit and cleanup. Extracted ~55 Duration constants across CLI
network defaults, alerting, daemon, ecosystem, executor, display, ember, nvpmu.
Removed 3 dead `#[allow(deprecated)]` from template modules. Confirmed: no files
>800L, all mocks test-gated, no prod `panic!`/`todo!`, all unsafe documented.
8,704 tests, zero clippy warnings.

**S248 (Phase C Batch 4 — VFIO Foundation Absorption + Deep Debt)**:
Absorbed 40 VFIO files into `toadstool-cylinder`: kernel ABI, ioctl wrappers,
DMA, PCI discovery, device layer, BAR cartography, vendor metal, memory topology.
gsp dependency resolved locally (RegisterAccess/ApplyError). ~10 more Duration
constants extracted. 8,704 tests, zero clippy warnings. 415 cylinder tests.

**S247 (Phase C Batch 3 — NVIDIA Backend Absorption + Deep Debt)**:
Absorbed complete NVIDIA hardware modules (identity, generation, pushbuf, ioctl,
QMD) into `toadstool-cylinder`. 294 cylinder tests. ~30 more Duration literals
extracted to named constants across 15 files. bar0/probe deferred (gsp dependency).
8,583 tests, zero clippy warnings.

**S246 (Phase C Batch 2 — MMIO + AMD Backend Absorption + Deep Debt)**:
Absorbed MMIO foundation modules (VolatilePtr, MmioRegion) and complete AMD GPU
backend (6 modules: AmdDevice, ioctl, PM4, GEM, generation profiles, shader binary
format) into `toadstool-cylinder`. 6 more hardcoded Duration literals extracted.
Full audit: zero production files >800L, all unsafe blocks documented, all mocks
behind test-feature gates. 8,430 tests, zero clippy warnings.

**S245 (Phase C Begins — toadstool-cylinder Crate + Deep Debt Sweep)**:
Created `toadstool-cylinder` crate for Phase C coral-driver absorption. Absorbed
foundational layer: DRM render node enumeration, sysfs/procfs path helpers,
hardware capabilities, driver error types, `ComputeDevice` trait. Environment
variables evolved from `CORALREEF_*` to `TOADSTOOL_*` with backward compatibility.
Last production `println!` migrated to `tracing`. 10 more hardcoded `Duration`
literals extracted to named constants. 8,349 tests, zero clippy warnings.

**S244 (Deep Debt — println→tracing, Duration Constants, Test Coverage, Clippy Fixes)**:
Migrated remaining production `println!` in cross-substrate-validation benchmark to
structured `tracing::info!`. Extracted 15+ hardcoded `Duration` literals to named constants
across 9 files in server, distributed, integration crates. Added async test coverage for
`GlowPlugClient::reacquire()` and `swap_device_orchestrated()`. Fixed new clippy lints
(`bool_to_int_with_if`, `unchecked_time_subtraction`). 8,289 tests, zero clippy warnings.

**S243 (Vestigial Cleanup — Legacy swap_device Removal, Capabilities Enhancement, Phase C Readiness)**:
Removed legacy `swap_device()` from `GlowPlugClient` (zero external callers, orchestrator
is production path). Evolved `reacquire()` to async orchestrator. Added `render_node` +
`device_id` to DRM GPU capabilities output (Phase C readiness for coralReef IPC cutover).
Removed stale `cuda` keyword. Dead code: `EmberSwapResult`, `find_driver_unbind_path`.
Phase C recon: coral-driver tree mapped (100+ files), no coral-reef dependency confirmed,
gsp/intel retained by coralReef. 8,285 tests, zero clippy warnings.

**S242 (Deep Debt — println→tracing, Magic Constants, ContiguousBytes Coverage, Dep Cleanup)**:
Migrated last library `println!` (`auto_config SystemSummary::display()`) to structured
`tracing::info!`. Extracted 20+ hardcoded `Duration` literals to named constants across
`biomeos_integration`, `runtime_discovery`, `security_hardening`, `performance_hardening`,
and `server/resource_estimator`. Added 5 direct `ContiguousBytes` tests for hw-safe
coverage gap. Cleaned orphan `pyo3` workspace refs in Python crate Cargo.toml (workspace
deps already removed per ecoBin v3.0). 8,286 tests, zero clippy warnings.

**S241 (Deprecated Stub Removal + Coverage Expansion + Phase C Planning)**:
Removed deprecated `cuda_impl` entirely (zero callers). Enhanced `SwapOrchestrator`
test coverage: 3 new tests covering failing `release` → `Skipped`, unhealthy swap
→ `Failed` health check, boot failure propagation. Created Phase C coral-driver
split plan (VFIO/DRM/AMD/NVIDIA → toadStool; GSP/Intel/compiler → coralReef).
65 glowplug tests, 8,281 total lib-only. Discovery timeout confirmed appropriate.

**S240 (Deep Debt Sweep — Test Refactor, println→tracing, Constants)**:
Smart-refactored `execution/tests.rs` (831L) into 4-submodule `tests/`
directory mirroring production structure. Migrated `neurobench-runner`
`println!` to `tracing::info!`. Extracted `DiscoveryEngine` inline timeout
to `DEFAULT_DISCOVERY_TIMEOUT_SECS`. Full audit confirmed: zero production
mocks, zero TODO/FIXME, zero `unreachable!()`, all unsafe SAFETY-documented,
`StubRuntimeEngine` is correct sentinel, deprecated `CudaBackend` properly
annotated. 8,278 tests, zero clippy warnings.

**S239 (Wave 8 Phase B — glowplug absorption)**:
Absorbed `coral-glowplug`'s sovereign boot lifecycle, swap orchestration,
and personality management. `SwapOrchestrator` now implements the full 7-step
lifecycle (`orchestrate_swap`, `execute_boot`). `SysfsSwapExecutor` replaces
`EmberClient` cross-process IPC. `GpuPersonality` unified with `NvidiaOracle`
and `Akida` variants. `GlowPlugClient` wraps `SwapOrchestrator` internally.
Capabilities updated to Phase B. 62 new glowplug tests, 2 new Phase B
capability tests.

**S238 (Deep Debt — Magic Numbers, println→tracing, deny.toml, JH-2 Audit)**:
Consolidated 20+ duplicated magic numbers across `distributed/`, `container/`,
`edge/`, and `host_config.rs` into named constants. Created `common::defaults`
module. Migrated `akida-models` zoo `println!` to structured `tracing`. Fixed
3 stale `deny.toml` comments. Audited JH-2: **all dispatch paths enforce all
three envelope dimensions — FULLY RESOLVED.**

**S237 (Wave 8 Phase A — coral-ember Absorption)**:
Absorbed coralReef `coral-ember` vendor lifecycle (NVIDIA/AMD/Intel/BrainChip/Generic),
observation types, ring metadata, sysfs abstraction, and error types into `toadstool-ember`.
Created `VfioResourceHandle` (first production `ResourceHandle` impl). Wired device pool
into `compute.dispatch.submit` path. `toadstool-server` now depends on `toadstool-ember`.
90 ember tests, 76 dispatch tests, clippy clean. Remaining absorption: Phase B (glowplug),
Phase C (cylinder + coral-driver), Phase D (local dispatch).

**S236 (Deep Debt — Magic Numbers + Match Safety + Test Refactor)**:
Extracted 9 magic numbers in `DiscoveryDefaults`, `DiscoveryConfig`, and
`EcosystemDiscoverer` to named constants. Eliminated `unreachable!()` in
`nvpmu/dma.rs` via exhaustive match with early return. Smart-refactored
`dispatch/tests.rs` (1020 LOC monolith) into `tests/` directory with 4
submodules (core_dispatch, shader, envelope, trio_contract). 72 dispatch
tests pass, clippy clean workspace-wide.

**S235 (Wave 8 Compute Trio Foundation)**:
BrainChip vendor ID fixed (0x1E7C canonical). `compute.dispatch.submit`
trio-standard IPC contract: `binary_b64`, `shader_info`, `dispatch_dims`,
buffer `data_b64`; responses include `timing`. `dispatch_capabilities`
returns `gpu_count`, `architectures`, `vfio_status`. +9 tests.

**S234 (IPC Env Var Expansion Contract)**:
Documented JSON-RPC methods as "pre-resolved only". `${VAR}`/`$VAR`
expansion is CLI-only (`load_workload_file`). Added `compute.execute` to
METHODS.md.

**S223 (Deep Debt — json_line.rs Smart Refactor + Coverage + Stale Comments)**:
Smart-refactored `btsp/json_line.rs` (905 LOC → 478 + 255 relay.rs + 189 negotiate.rs);
zero files >800 LOC in production code. Production `unwrap()` audit: confirmed zero
production unwraps (all in tests/docs). Fixed stale hardcoded `/tmp/ecoPrimals/discovery/`
comments in `integration/protocols/src/client/discovery.rs` → capability-based language.
Added 12 inline tests to `server/src/resource_validator/analysis.rs` (`identify_gaps` +
`generate_warnings`). All quality gates green.

**S222 (primalSpring ironGate Audit — Sandbox + Env Expansion + Specs + Discovery)**:
Responded to primalSpring ironGate provenance pipeline audit (3 gaps for toadStool):
- **Gap 2 — Sandbox `working_dir` override**: `apply_security_context` now accepts
  workload `working_dir`. For `None` isolation, always honoured. For `Basic`/`Standard`,
  honoured if path is under `temp_dir()` or in `trusted_directories`
  (`SecuritySpec.trusted_directories` → `filesystem_security.allowed_write_paths`).
  Enhanced/Maximum ignore it. Previously `/tmp` was hardcoded for Standard.
- **Gap 8 — Env var expansion in TOMLs**: `load_workload_file` now runs
  `expand_env_vars` on raw content before deserialization. Handles `${VAR}`,
  `$VAR`, and `$$` escape. `$HOME`, `${WETSPRING_DIR}` etc. expand correctly.
- **`display.composite` spec**: Added JSON-RPC method table, design constraints,
  prerequisites to `DISPLAY_BACKEND_SPEC.md` (PG-42 follow-on).
- **`transport.bridge` spec**: Added JSON-RPC method table, design constraints,
  prerequisites to `HARDWARE_TRANSPORT_SPEC.md` (PG-42 follow-on).
- **Discovery hierarchy**: Documented primalSpring 5-tier escalation in
  `primal_sockets/paths.rs` and `CONTEXT.md`.
- **`convert_security_context` wired**: Now parses `SecuritySpec.isolation` string
  to `IsolationLevel` (was hardcoded `Standard`).
- **Coverage push**: +26 new tests (9 security resolve, 8 isolation parse/trusted,
  7 env expansion, 1 E2E TOML, 1 trusted dir). **22,821 tests**, 0 failures.

**S221 (Deep Debt — Capability Names + Dep Hygiene + Stub Evolution + Coverage)**:
Comprehensive deep-debt sweep:
- **Hardcoded primal names**: All `barraCuda/coralReef` references in error
  messages, deprecation attrs, and docs across 10 files evolved to capability-based
  language (`gpu.dispatch.opencl capability provider`).
- **Dependency hygiene**: `reqwest` upgraded 0.12→0.13 on edge crate (aws-lc-rs
  replaces ring as default rustls crypto provider). `ring` no longer in resolved
  workspace dependency graph.
- **Production stub**: `OSLayerManager::execute_with_os_layer` fallback evolved
  from synthetic success to `not_supported` (S220). `verify_migration_success`
  evolved from always-true to honest `false` with warning (was dead code).
- **Unsafe audit reconciliation**: Literal `unsafe {` block count is **46** (not
  49 from S216 — S215/S218 likely removed 3 during BTSP refactors). All 46 are
  kernel FFI / mmap / ioctl / volatile MMIO / plugin loading. All SAFETY-documented.
  None have safe-Rust replacements without performance loss.
- **Coverage push**: +20 new tests — daemon routes (11), zero_config configuration (9).
  **22,580 tests**, 0 failures.

**S220 (primalSpring Phase 58 Audit Response — Coverage Push + Stub Evolution)**:
Responded to primalSpring Phase 58 debt handoff (4 items for toadStool).
Item 1 (Phase 3 transport encryption HIGH) confirmed **RESOLVED** in S215+S218 —
all 6 verification checks pass (negotiate→AEAD→encrypted framing, server+daemon).
Item 2 (coverage push MEDIUM) addressed: +22 new tests across 4 modules
(`wasm/metrics` 7 tests, `stub_runtime_engine` 7 tests, `os_layer/manager` 4 tests,
`container/engine` 4 tests). Evolved `OSLayerManager::execute_with_os_layer` fallback
from synthetic success to `ToadStoolError::not_supported`. Items 3–4 (display.composite,
transport.bridge LOW) confirmed as unimplemented future features needing spec first.
**22,560 tests**, 0 failures, clippy clean.

**S219 (Deep Debt — Production Stubs + Lock Safety + Coverage Expansion)**:
Evolved 3 remaining production stubs to typed errors: `CoordinationConnection`
gRPC TCP/MQ health checks now return `not_supported` instead of silent `Ok(())`;
`LegacyCompatibilityLayer::execute_with_compatibility` now returns `not_supported`
instead of fake `Ok(default)`; monitoring `reporting.rs` mutex `.expect()` calls
evolved to `Result<_, ResourceMonitorError::LockPoisoned>`. Made `/tmp/biomeos-runtime`
fallback configurable via `BIOMEOS_RUNTIME_DIR` env. Added 98 new tests across
`ember` (26) and `glowplug` (45) crates. **22,538 tests**, 0 failures.

**S218 (BTSP Phase 3 Transport Switch Verification)**:
Closed primalSpring audit finding re: Phase 3 transport switch. Verified
that after `btsp.negotiate` succeeds, both server and daemon exclusively
use encrypted framing — no NDJSON fallback in the encrypted loop. Added
15 new tests including full E2E negotiate→encrypted frame exchange.
Documented BufReader pipelining hazard. Fixed 3 more flaky `primal_sockets`
discovery tests with `temp_env` isolation. **22,440+ tests**, 0 failures.

**S217 (Deep Debt — Flaky Test Fix + Orphan Module Recovery + Coverage Expansion)**:
Fixed long-standing flaky `primal_sockets` env-var race condition by wrapping
convenience API tests in `temp_env::with_vars`. Recovered 6 orphaned source
modules in `integration-primals` crate (error types, JSON-RPC client,
orchestrator, service manager, manifest, registry) — wired into module tree
with `allow(missing_docs)` for incremental doc completion. Added 35+ new
inline tests across 5 previously-untested modules. All workspace tests
(22,429+) pass with 0 failures.

**S216 (Deep Debt — Production Stub Evolution + Dependency Hygiene + Lock Safety)**:
Comprehensive deep-debt sweep across all dimensions:
- **Production stubs**: Message queue coordination transport evolved from
  fabricated `Success` to proper `NotSupported` error. No remaining synthetic
  success paths in production code.
- **Lock safety**: `ResourceOrchestrator` all 12 `.expect("lock poisoned")`
  calls evolved to `Result<_, OrchestrationError::LockPoisoned>`. Both
  `WorkloadOrchestrator` (S213) and `ResourceOrchestrator` (S216) now use
  recoverable error handling for lock poisoning.
- **Dependency hygiene**: `tar` advisory fixed (0.4.44→0.4.45), yanked
  `drm` 0.14.2 resolved to 0.14.1, `deny.toml` stale skip entries removed.
  `ring` banned; conditional transitive dep via quinn-proto/rustls-webpki only.
  All four `cargo deny check` gates pass clean.
- **Audit**: No production files >800 LOC (except `btsp/json_line.rs` 905L, added
  S218). All 46 unsafe blocks are legitimate hw/FFI containment. All hardcoded paths are env-configurable. All `Box<dyn Trait>`
  usages are open-by-design (runtime registration). Zero clippy warnings.

**S215 (BTSP Phase 3: Encrypted Channel — ChaCha20-Poly1305)**:
Implemented BTSP Phase 3 server-side `btsp.negotiate` handler and encrypted
framing for all JSON-RPC paths (server + daemon). After Phase 1 handshake,
clients can upgrade to ChaCha20-Poly1305 encrypted channel via `btsp.negotiate`
JSON-RPC call. Key derivation uses HKDF-SHA256 with directional info strings
(`btsp-session-v1-c2s`/`btsp-session-v1-s2c`), matching primalSpring client
wire format. Null cipher fallback preserved for backward compatibility.
**22,429 tests**, 0 failures, clippy clean, fmt clean.

**S214**: PG-46 resolved (connection reuse + timeout alignment + timing).

**S213 (Deep Debt — Lint Reason Sweep + Capability-Based Names + Orchestrator Resilience)**:
Completed three-phase deep debt evolution:
- **Phase 1**: Added `reason = "..."` to all remaining bare `#[allow]`/`#[expect]`
  attributes across 12 files (network config, service mesh, mdns, monitoring
  collection, validation, ecosystem discovery, ecosystem types, interned strings,
  tarpc client, server config). Workspace now fully lint-reason compliant.
- **Phase 2**: Evolved GPU backend stubs from hardcoded primal names
  (`barraCuda`/`coralReef`) to capability-based discovery language
  (`gpu.dispatch.cuda` capability provider). Doc comments, deprecation notes,
  and error messages all reference capability URIs instead of specific primals.
- **Phase 3**: Evolved `WorkloadOrchestrator` lock handling from `expect("lock
  poisoned")` panics to proper `Result<_, OrchestrationError::LockPoisoned>`
  returns. `register_substrate`, `num_substrates`, and `stats` now return
  `Result`. All production `expect("lock poisoned")` eliminated from
  orchestrator code path. 0 failures, clippy clean, fmt clean.

**S212 (Coverage Push — 83.6% → 90% target)**:
Targeted coverage expansion across 10 previously-untested production files.
Added inline `#[cfg(test)]` modules with ~100 new tests covering: server
identity/capability/discovery handlers, job handler error paths and gate
routing, CLI metrics collectors (system/process/network dispatch), platform
monitoring Linux proc parsers and live-process metrics, auto_config platform
detection (Linux/macOS/Windows/unknown + hardware scaling), config generation
(small/large hardware, security, history cap, optimizations), NL template
construction and fallback chains, config builder chaining and full build,
distributed security provider dispatch via mock (encrypt/decrypt roundtrip,
sign/verify, permission lifecycle, health), crypto_dispatch provider identity
and capabilities. **1,004 new test lines across 10 files**. 0 failures,
clippy clean, fmt clean.

**S211 (Deep Debt — Lint Reason + Dep Unification + Feature Cleanup + hw-safe Expect→Result)**:
Completed comprehensive lint evolution: all remaining production `#[expect]`
attributes evolved to include `reason = "..."` (~30 sites across 25 files).
Workspace dependency unification: `tokio`, `serde`, `uuid` in `runtime/edge`
and `tokio` dev-dep in `akida-driver` converted to `{ workspace = true }`.
Stale feature flags removed: `pure-rust` (cli), `industrial`, `embedded-hw`
(specialty). hw-safe `expect()` calls evolved to `Result`: `HugePageMemory`
and `DeviceMmap` null-pointer post-mmap checks now return `NullPointer` error
variant instead of panicking. **7,842 lib-only** tests, 0 failures, clippy
clean, fmt clean.

**S210 (PG-46: BTSP Handshake Timeout)**:
Added bounded timeouts to JSON-line BTSP handshake relay. Total handshake
budget: 5s default (`BTSP_HANDSHAKE_TIMEOUT_SECS`). Per-BearDog-RPC budget:
3s default (`BTSP_RPC_TIMEOUT_SECS`). `UnixJsonRpcClient::call_with_timeout`
added. `BtspJsonLineError::Timeout` variant for clear error reporting.
Resolves PG-46 (short-timeout reads returning empty responses due to
unbounded handshake latency). **7,842 lib-only** tests, 0 failures.

**S209 (Deep Debt — Lint Reason + Dep Unification + Auth Capability)**:
Completed comprehensive lint evolution: all remaining crate-level `#![allow]`
attrs evolved to include `reason =` (7 embedded/neuromorphic/native/testing
crates). ~30 production `#[expect(deprecated)]` / `#[allow(deprecated)]`
attrs upgraded with `reason =`. Workspace dependency unification: `sha2`,
`serde_json`, `tracing`, `thiserror`, `tracing-subscriber`, `tokio-test`
converted to `{ workspace = true }` in 23 Cargo.toml files. Auth backend
evolved: hardcoded `well_known::BEARDOG` issuer fallback replaced with
capability-based `capabilities::CRYPTO`. Stale feature flags removed from
excluded `runtime/python` crate (`ai-ml`, `squirrel-preparation`).
**7,842 lib-only** tests, 0 failures, clippy clean, fmt clean.

**S208 (Deep Debt — Unsafe Allow + Feature Hygiene + Expect→Result)**:
Resolved **D-GLOWPLUG-ALLOW** (removed unnecessary `#[allow(unsafe_code)]`
from `glowplug/mod.rs` — module contains no unsafe code),
**D-CLI-FEATURES** (4 empty no-op feature flags `ecosystem`/`universal`/
`monitoring`/`templates` removed from CLI crate; test modules ungated since
underlying code always compiles; `gpu-ai` stale comment corrected),
**D-EXPECT-TO-RESULT** (`InputManager::subscribe_events` evolved from panic
to `Result`; `ProtocolEngine::build_*` methods evolved from `.expect()` to
`Option::insert` — zero production panics; transport handshake `expect`
replaced with array indexing), **D-EDGE-PORTS** (edge discovery port
literals 22/80/8080 extracted to `well_known_ports` module constants).
7,842 lib tests, 0 failures, clippy and fmt clean.

**S207 (Self-Registration via DISCOVERY_SOCKET)**: Resolved **D-SELF-REGISTRATION**
(`register_with_coordination()` evolved to `register_with_discovery()` — sends
`ipc.register` to Songbird via `DISCOVERY_SOCKET` with `compute.dispatch` +
`compute.capabilities` + `unix://` endpoint. DaemonServer also self-registers.
`find_by_capability` evolved to use `ipc.find_capability` via discovery path.
Old functions deprecated with migration path). 7,842 lib tests, 0 failures.

**S206 (Lint Evolution + Dep Hygiene + Feature Cleanup)**: Resolved **D-LINT-FULL**
(all ~40 bare `#[allow(...)]` in production evolved to `#[allow(..., reason = "...")]` —
17 `unsafe_code` modules, ~23 clippy/deprecated/async-fn-in-trait allows), **D-DEP-UNIFIED**
(`humantime-serde`, `rand`, `tokio-util`, `temp-env` unified to `{ workspace = true }` in 20+
crate Cargo.toml files), **D-FEATURE-STALE** (GPU `spirv`/`jit`/`testing` features + deps
removed; testing `integration-tests`/`benchmarks`/`wiremock` removed — none referenced in
source), **D-MOCK-DEFAULT** (`test-mocks` removed from `toadstool` core default features —
production builds no longer compile mock backends; testing crate explicitly enables it).
7,841 lib tests, 0 failures, clippy and fmt clean.

**S205 (Phase 55 — Crypto + Discovery)**: Resolved **D-PLAINTEXT-DISPATCH**
(compute payloads now encrypted via Tower `crypto.encrypt` before dispatch,
decrypted via `crypto.decrypt` on result — graceful standalone fallback).
Resolved **D-DISCOVERY-SOCKET** (`DISCOVERY_SOCKET` env var wired as
highest-precedence tier for coordination/discovery capability resolution;
`SocketPathEnv`, `resolve_capability_socket_fallback`, `query_providers` updated).
Added `retrieve_purpose_key()` to `SecurityClient` for BearDog `secrets.retrieve`
purpose key delegation. 7,841 lib tests, 0 failures, clippy and fmt clean.

**S204 (Deep Debt Evolution)**: Resolved **D-SAFETY-DOCS** (13 `// SAFETY`
comments added to `ffi_loader.rs` — last file without them), **D-HARDCODED-IDS**
(`toadstool-main`/`toadstool-primary` → `INSTANCE_ID`/`PRIMAL_NAME` constants;
mDNS duplicate `"_toadstool._tcp.local."` → `TOADSTOOL_SERVICE_TYPE`),
**D-DEP-HYGIENE** (`serde_yaml_ng` unified to `workspace = true` in 5 crates;
unused `humantime-serde` removed from CLI; `rustix` aligned 1.0→1.1 in
secure\_enclave; stale WASM/zstd comment corrected), **D-MOCK-ISOLATION**
(`InMemoryAgentBackend` + `AgentBackendDispatch::InMemory` +
`AgentDeploymentManager::with_inmemory` gated behind `#[cfg(any(test,
feature = "test-mocks"))]`), **D-LINT-EVOLUTION** (bare `#[allow]` blocks
in 9 crate roots + 1 struct → `#[allow(..., reason = "...")]`),
**D-DENY-CLEANUP** (stale `BSD-3-Clause-Clear` license removed; `zstd-sys`
ban uncommented/active; `ring` clarify documented as defensive).
7,832 lib tests, 0 failures, clippy and fmt clean.

**S177 (Deep Debt Evolution)**: Resolved **D-PROD-STUBS** (StubRuntimeEngine
`ToadStoolError::configuration` with capability guidance; `NoopCryptoProvider`
unchanged), **D-AUTH-OVERSTEP** (JWT issuer from `TOADSTOOL_AUTH_ISSUER` with
BEARDOG backward-compat default), **D-STALE-FEATURES** (~20 stale feature flags
removed across 10 crates), **D-OPENCL-DEPRECATED** (deprecated OpenCL stubs
removed; `DiscoveryMethod::{Kubernetes,Consul}` removed from
`capability_discovery/types.rs`). Also: workspace `base64` unified; `deny.toml`
tightened; 7,789 lib tests, 0 failures, clippy and fmt clean.

## Active Debt

Outstanding technical debt that still requires active engineering work (seven
items).

### D-TOOLCHAIN-DRIFT — Active (S382)
**Scope**: Workspace | **File**: `rust-toolchain.toml`
`channel = "stable"` is pinned with **no version**, so the toolchain floats.
It has advanced to **1.97.1** and both CI gates — `cargo fmt --all -- --check`
and `cargo clippy --workspace --all-targets -- -D warnings` — were **failing**
while the root docs claimed "all quality gates green". The docs were true when
written; the compiler moved underneath them.
**S382**: 542 files reformatted; workspace lib clippy warnings 682 → 192 via
`--fix`. One genuine bug surfaced (see below). Remainder needs judgement:
100× needless `async`, 11× unfulfilled `#[expect]`, 8× missing `# Errors` docs,
5× needless `Result`.
**Root cause of the *drift*, not the lints**: nothing tells us the toolchain
moved. A green badge from a pinned CI image and a red local gate are the same
repo.
**Closure**: pin an explicit version, and bump deliberately. A floating pin
turns every compiler release into an unannounced, unattributed change.

### D-TEST-COMPILE — Resolved (S383)
**Scope**: Workspace | **Metric**: `cargo test --workspace --no-run`
Twelve test targets in `toadstool-cli`, `toadstool-distributed`, and
`toadstool-runtime-gpu` **do not compile**, so their tests have never run. A
build failure is not a test failure, so a green `cargo test` on the passing
crates hides them entirely — this is invisible unless compilation is checked as
its own question.
**S382**: unblocked 21 test files (awaited-sync calls, missing feature gates,
`RwLock` type drift) — 113 tests now run, 510 compile-skip behind non-default
features. The remainder need real fixes, not mechanical ones: `RwLockReadGuard` lifetime errors (45× E0277) and a `wgpu`
trait-resolution overflow (11× E0275).
**Root cause found S382 (audit)**: CI runs `cargo test --workspace --lib`.
`--lib` never builds or runs a `tests/` directory — 731 files, ~13,102 test
functions, ungated. `clippy --all-targets` would catch the rot, so either CI is
not executing (workflows are GitHub-format, `origin` is Forgejo) or it is red
and unattended. **Unresolved — check on golgiBody.** Every quality claim in the
root docs is downstream of that answer.
**Closure**: `cargo test --workspace --no-run` exits 0 *and* runs as a CI gate;
decide whether the feature-gated suites are meant to execute at all.

**S383 — resolved. `cargo test --workspace --no-run` exits 0.** The remaining
targets fell to four fixes, and the gate is now in CI so this cannot silently
return.

The E0277s were not test bugs. Three *production* functions held a
`std::sync` guard across an `await`, which makes the future `!Send` — the tests
were the first callers to `tokio::spawn` them, so they were the first to notice:

| Site | Guard held across | Consequence |
|---|---|---|
| `runtime/mod.rs::execute` | `engine.execute().await` | engine registry read-locked for the whole workload; registration blocked behind long runs |
| `cli executor/commands/logs.rs::show_logs` | `tail_log_file().await` | `!Send`; an explicit `drop` was present but the borrow kept the guard in the generator |
| `cli executor/commands/down_list.rs::list_biomes` | `print_biomes_table().await` | `!Send`; `drop` placed *after* the await |

All three now take an owned snapshot (or clone the `Arc`) inside a block and
release the lock before awaiting. This is the same defect fixed in
`AgentBackend::get_provider` — a *fourth* instance, which makes it a pattern
worth linting rather than fixing case by case.

**S383b — the lint found six more.** `clippy::await_holding_lock` is now
`deny` at the workspace root. Enabling it turned a four-instance hand-count
into ten:

| Site | Note |
|---|---|
| `ecosystem/communication::send_heartbeat` | guard held through the network send |
| `os_layer/manager::execute_with_os_layer` | awaited *inside* the iteration holding the guard |
| `workload_migration/planner::evaluate_migration_targets` | guard spanned a whole round of provider capability/cost queries |
| `security/monitoring::record_resource_snapshot` | had a correct `drop`; scoped for clarity |
| `runtime/gpu/engine/meta::get_statistics` | a **std** guard spanning a **tokio** `.read().await` — mixed lock families in one function |
| `auth_backend_evolved::get_provider` | ← |
| `storage_backend_evolved::get_provider` | ← copy-paste siblings of the S382 `AgentBackend` fix |

The last two matter most as a process lesson: S382 fixed `AgentBackend::get_provider`
and stopped. The identical function had been copy-pasted into the auth and
storage backends, and fixing one instance of a duplicated defect left two live.
**When a fix lands, grep for the shape of the bug, not just the symptom.**

Two structural changes were needed rather than local ones. `CloudProviderRegistry`
now stores `Arc<P>` instead of `Box<P>` and exposes `handle()` — with `Box`,
`get()` borrows from the registry, which pins the guard for as long as the
provider is in use, so no amount of local rearrangement fixes it. The OS layer's
`compatibility_layers` map went the same way.

**Verifying the lint is not inert**: a lint that has never fired is
indistinguishable from one that cannot. The pre-fix shape was re-injected into
`RuntimeOrchestrator::execute` and clippy was confirmed to reject it before the
`deny` was trusted. That check also exposed a measurement error — `-p toadstool-core`
is `crates/toadstool-core`, a *different* package from `crates/core/toadstool`
(`-p toadstool`), so an earlier verification run had tested the wrong crate.
**Two packages differing only by path/name arrangement is itself a trap.**

The E0275 `wgpu` overflow was a red herring: raising `recursion_limit` to 256
in the one affected test revealed it had been *masking* the third `!Send` bug.
A resolver overflow can hide a real error underneath it.

Also fixed: `tokio`'s `process` feature moved to `cli` dev-dependencies (test-only,
kept out of the shipped binary), and a third `std`/`tokio` `RwLock` drift site.

Recovered: 25 tests in `detection_coverage_tests`, 79 in `gpu_coverage_s155_tests`.
Still open: whether the feature-gated suites are meant to execute at all, and the
CI `--lib` question above.

### D-SUBSTRATE-DETECT-ALL — Active (S383)
**Crate**: `distributed` | **Metric**: `UniversalSubstrateCapabilities::detect_all()` exists
`universal::substrate` module docs advertise `detect_all()`, and a
`legacy-scheduler`-gated unit test calls it, but **it was never implemented**.
`substrate_detection` returns `Vec<PlatformType>`; the capability struct has ten
separately-typed fields (`TraditionalPlatform`, `OperatingSystemSupport`, …,
~3,067 lines across 10 files) with no conversion between the two hierarchies.
The missing piece is that mapping layer, not the detectors.
The two specification tests are kept beside the gap under `#[cfg(any())]` in
`tests/detection_coverage_tests/universal_substrate_capabilities.rs`.
**Constraint**: the mapping must not synthesise entries for platforms it cannot
observe. Reporting an unobserved platform is the phantom-Intel-GPU bug (S382) in
another costume — an honest empty vector beats a plausible invented one.
**Closure**: `detect_all()` implemented against real probes, both tests re-enabled.

### D-VRAM-NATIVE — Active (S382)
**Crate**: `core/cylinder`, `auto_config/hardware`
Total VRAM has **no native source on NVIDIA**. `amdgpu` publishes
`mem_info_vram_total`; the proprietary driver does not, and unbound or
`vfio-pci` devices have no driver to ask. Detection now reports VRAM only where
measurable and treats unknown as neutral in scoring rather than zero.
The BAR1 aperture is **not** a substitute — it measures host-visible VRAM, not
capacity (measured: 12 GB K80 die → 16 GiB BAR; unbound Titan V → 256 MiB).
**Remaining**: read capacity from BAR0 `PFB` registers in cylinder's privileged
path. Would close the last real gap left by dropping `nvidia-smi`, which now
survives in exactly one place — live used/free telemetry in `query_gpu_memory`.

### D-HW-LEARN-VERIFY — Active (evolved)
**Crate**: `core/hw-learn` | **File**: `applicator/verify.rs`
**S203**: Replaced stringly debt messages with `VerificationResult` (`Success` /
`Mismatch` / `Unavailable` / `Error`). Register and BAR-mapped memory checks use
`RegisterAccess` when attached; compute readback uses optional `GpuReadbackAccess`;
`Unavailable` carries `UnavailableReason` (no register access, no GPU readback path,
VFIO-only apertures). `RecipeApplicator::with_gpu_readback` wires readback.
**Remaining**: nouveau DRM UAPI register query without BAR mmap, full VRAM/VFIO probes.

### D-EMBEDDED-PROGRAMMER
**Crate**: `runtime/specialty` | **Feature**: `embedded-placeholder-impls`
USB/serial/parallel **transport** is still absent — operations that would clock bits on the wire
return `TransportNotConfigured` after validation succeeds.
**Evolved (protocol)**: `embedded/chip_database.rs` (AVR/PIC signatures, voltage and ISP/ICSP
clock bounds, EPROM sizes), `embedded/protocol_engine.rs` (`ProtocolEngine`, AVR ISP 4-byte
frames, PIC18 ICSP entry/key + opcode stream, parallel EPROM read block encoding), extended
`EmbeddedProgrammerError` (address/data/config/operation variants). `GenericProgrammer` /
`EPROMProgrammer` parse `connection_params` (`family`, `chip`, `clock_hz`, `voltage_mv`, …),
run chip DB validation on `initialize`, build protocol sequences on `connect`, and validate
ranges/alignment before returning transport errors on `read_memory` / `write_memory` / `erase` /
`verify`. `embedded/protocol.rs` delegates signature checks to the chip database.
**Remaining**: real adapters, MISO modeling, PE/high-level PIC routines.
Files: `embedded/chip_database.rs`, `embedded/protocol_engine.rs`, `embedded/errors.rs`,
`embedded/protocol.rs`, `embedded/programmers.rs`, `embedded/programmer_impls/{mod,init,generic,eprom,tests}.rs`.

### D-EMBEDDED-EMULATOR
**Crate**: `runtime/specialty` | **Feature**: `embedded-placeholder-impls`
**Evolved (CPU)**: `embedded/cpu6502/{mod,alu,decode,tests}.rs` (NMOS 6502 subset: loads/stores, ALU,
branches, JSR/RTS/JMP, stack, cycle counts — smart-refactored S173 from monolithic 828L file) and
`embedded/cpuz80.rs` (NOP/HALT, LD r,r', ALU, JP/JR/CALL/RET, LD A,imm, block-style `ED` opcode).
`Emulator6502` / `EmulatorZ80` wrap cores with breakpoints and lifecycle;
`emulator_impls/{mod,mos6502,z80,tests}.rs` implements `EmbeddedEmulator`
(init/load/start/stop/step/registers/memory/status — smart-refactored S173 from monolithic 717L file).
`EmbeddedEmulatorError::NotReady` covers uninitialized paths; `CoreNotAvailable` is unused in the
default build. **Remaining**: decimal-mode 6502, full Z80 prefix tables / timing, peripherals, remote
debug transport (GDB), cycle-accurate vs instruction-count models.
Files: `embedded/cpu6502/{mod,alu,decode,tests}.rs`, `embedded/cpuz80.rs`, `embedded/emulators.rs`,
`embedded/emulator_impls/{mod,mos6502,z80,tests}.rs`, `embedded/errors.rs`.

### D-COVERAGE-GAP
**Scope**: Workspace | **Metric**: `cargo llvm-cov`
Line coverage at ~85%+ (target: 90%). S294–S298: +174 tests. Gap concentrated in integration crates,
runtime backends (GPU/container/WASM), and distributed coordination paths.
`cudarc` blocker resolved S197 (removed). `--all-features` should now work on
machines without CUDA toolkit.
**S203l**: +29 tests across 4 previously-untested production modules:
coordination messaging (complexity analysis, subtask estimation), coordination transport
(HTTP removed, gRPC **deleted S319**, MQ success), scheduler config defaults, container engine
(resource validation, workload support, capabilities).
**S203n**: +129 tests across 15 previously-untested production modules:
server (shader dispatch param parsing, system query helpers, cross-gate routing),
distributed (coordination discovery core/registry/client, crypto validators),
CLI (network config security/reliability/traffic validation),
