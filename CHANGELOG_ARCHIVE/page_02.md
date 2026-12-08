### Session S266 (May 20, 2026) — Sandbox working_dir Production + Upstream Clippy

primalSpring Wave 31 horizon resolution: data dependency staging + sandbox working_dir + upstream debt.

- ADDED: Pre-dispatch `data_dependencies` validation in `execute_workload` — checks file existence, optional dep degradation, BLAKE3 integrity verification
- ADDED: `blake3` dependency to CLI crate (pure Rust, no C/asm)
- WIRED: `SandboxSpec.working_directory` into `CrossPlatformSandboxManager::create_sandbox` — creates directory inside sandbox, stores in metadata
- FIXED: 90+ upstream clippy errors from new cylinder modules (`ce_validate`, `sovereign_tiers`, `pmu_investigate`, `pushbuf`)
- FIXED: Upstream API removal — `adopt_anchor_fds` dropped from `ComputeDevice`, `skip_cold_memory_training` dropped from `SovereignInitOptions`
- FIXED: Server dispatch `Default::default()` → `SovereignInitOptions::default()`, `_sysfs_bar` → `sysfs_bar`, `_cache` → `cache_guard`, collapsed `if let`, `map().unwrap_or()` → `map_or()` / `is_some_and()`
- FIXED: `primal_announce` re-export lint (function pending handler dispatch wiring)
- REMOVED: `compute.fan_out` tests (method dropped upstream from `DispatchHandler`)
- TESTS: 7 new data dependency validation tests (existence, BLAKE3 match/mismatch, optional deps, remote skip)
- REMOVED: `compute.fan_out` from DIRECT_JSONRPC_METHODS + wire_l3 cost estimates (handler dropped upstream)
- FIXED: Crate count in sporeprint 64 → 46 (actual workspace members)
- METRICS: 86 JSON-RPC methods, 9,055 lib tests, 0 clippy warnings, deny clean

### Session S265 (May 20, 2026) — sporePrint pappusCast Wave 28

primalSpring Wave 28 sporePrint contribution: validation surface + CI dispatch.

- ADDED: `sporeprint/validation-summary.md` — primal status, test metrics, hardware substrates, capabilities
- ADDED: `sporeprint/README.md` — sporePrint contribution guide
- ADDED: `.github/workflows/notify-sporeprint.yml` — CI dispatch to sporePrint on push (type: primal, content: true)
- FIXED: README JSON-RPC method count (83 → 85, was stale since S263)
- METRICS: 85 JSON-RPC methods, 9,028 lib tests, 0 clippy warnings, deny clean

### Session S264 (May 18, 2026) — Stale Socket Cleanup: primalSpring Audit Response

primalSpring stale socket cleanup audit response: server-side socket hygiene hardened.

- FIXED: CLI daemon shutdown now removes socket file (was no-op stub)
- FIXED: CLI daemon now handles SIGTERM in addition to SIGINT (was ctrl_c only)
- ADDED: `DisplayServer` Drop impl — removes display socket on drop
- AUDITED: All 6 UDS bind sites already do `unlink()` before `bind()` (no changes needed)
- AUDITED: UniBin server already cleans up both sockets + legacy symlink on SIGINT/SIGTERM
- AUDITED: `IpcServer::Drop` already removes Unix socket files
- FIXED: 20+ pre-existing Rust 1.92 clippy issues across upstream code (`if_not_else`, `ignored_unit_patterns`, `collapsible_if`, `map_unwrap_or`, `default_trait_access`, `new_without_default`, `unnecessary_literal_bound`, `type_complexity`, `needless_late_init`, `too_many_arguments`, `items_after_statements`, `used_underscore_binding`, `collection_is_never_read`, `single_match_else`, `io_other_error`, `match_wildcard_for_single_variants`, `unfulfilled_lint_expectations`)
- METRICS: 85 JSON-RPC methods (direct), 9,028 lib tests, 0 clippy warnings, deny clean

### Session S263 (May 17, 2026) — Stadial Gate: primalSpring Audit Response

primalSpring Wave 22 stadial gate audit response: universal standards compliance, upstream `compute.fan_out` implementation, composition gap closure.

- ADDED: `compute.fan_out` JSON-RPC endpoint — DAG-aware dispatch of clone-level work units with substrate filtering, auto-generated dispatch_id, and per-unit assignment/queuing status (wetSpring upstream ask for Tenaillon 2016 264-clone parallelism)
- ADDED: `primal.announce` JSON-RPC endpoint — self-registration broadcast for mesh discovery (stadial standard)
- ADDED: `btsp.capabilities` in `capabilities.list` response — BTSP transport security capability declaration
- ADDED: `device` capability type in `capabilities.list` — VFIO management and GR init
- EVOLVED: `capabilities.list` response shape — added `capabilities` array + `count` field per `CAPABILITY_WIRE_STANDARD.md` envelope (backward-compat: `provided_capabilities` retained)
- EVOLVED: `DataDependency` struct in workload TOML spec — `name`, `source`, `blake3`, `required` fields for input data staging (composition gap with nestGate)
- SECURITY: Banned `aws-lc-sys` in `deny.toml` per `SOVEREIGNTY_STANDARDS.md` dark forest gate
- FIXED: `#[expect(non_camel_case_types)]` in `gguf.rs` — added `reason`
- FIXED: 4 pre-existing clippy issues from Rust 1.92 (`manual_is_multiple_of`, `collapsible_if`, `needless_late_init`, `unnecessary_cast`, `too_many_arguments`)
- EVOLVED: Workspace version `0.1.0` → `0.2.0` (reflecting Phase D maturity, stadial readiness)
- ADDED: Semantic aliases `ember.fan_out`, `sovereign.fan_out` for `compute.fan_out`
- ADDED: Wire L3 cost entry for `compute.fan_out` (high energy, GPU-capable)
- ADDED: 12 new tests — fan_out validation (5), capabilities envelope (2), primal.announce (1), shader_info + gr_init (from S262, 4)
- METRICS: 85 JSON-RPC methods (direct), 8,945 lib tests, 0 clippy warnings, deny clean

### Session S262 (May 14, 2026) — Diesel Engine Completion: GR Init IPC + Shader Metadata Aliases

hotSpring diesel engine completion audit response: exposed `init_gr_context` over IPC, wired coralReef shader metadata aliases into QMD path.

- ADDED: `device.gr.init` / `compute.context.init` JSON-RPC endpoint — accepts `bdf` and `method_entries: [[register, value], ...]` for GR context initialization on warm-caught NVIDIA GPUs
- ADDED: Semantic aliases `ember.gr.init`, `sovereign.gr.init` for GR context init
- ADDED: Optional `gr_init_entries` parameter on `device.vfio.roundtrip` — inline GR context init in same VFIO session as dispatch
- EVOLVED: `init_gr_context()` promoted from inherent method to `ComputeDevice` trait — default returns `Unsupported`, NVIDIA impl submits via GPFIFO
- EVOLVED: `resolve_shader_info()` helper — accepts both toadStool-native field names (`gpr_count`, `shared_mem_bytes`, `barrier_count`, `local_mem_bytes`) and coralReef `CompilationInfoResponse` field names (`gprs`, `shared_memory`, `barriers`, `local_memory`), native names preferred
- EVOLVED: Deduplicated 3 inline shader_info parsing sites into single `resolve_shader_info()` (try_local_dispatch, device_vfio_roundtrip, dispatch_submit)
- ADDED: Wire L3 cost entries for `device.gr.init` and `compute.context.init`
- ADDED: 8 new tests — shader_info alias resolution (4), device.gr.init validation (3), init_gr_context trait default (1)
- METRICS: 83 JSON-RPC methods (direct), 8,849 lib tests, 0 clippy warnings, deny clean

### Session S261 (May 14, 2026) — Deep Debt Sweep + hotSpring Audit Acknowledgement

hotSpring upstream evolution debt audit: toadStool confirmed clear (1 joint item remaining — FECS GR method entries from hotSpring experiments 184-190). Deep debt sweep fixes.

- FIXED: 3 `#[expect(clippy::expect_used)]` in `crates/testing/src/helpers/isolation.rs` — added `reason = "test helper — panic on misuse is the intended contract"`
- FIXED: `#[allow(dead_code)]` in `examples/cooperative_network_demo.rs` — added `reason`
- FIXED: `#[allow(dead_code)]` in `fuzz/fuzz_targets/fuzz_jsonrpc_parse.rs` — added `reason`
- FIXED: `#[allow(clippy::await_holding_lock)]` in `toadstool_client_impl_tests.rs` — added `reason`
- FIXED: Hardcoded primal name "hotSpring v0.6.25 spectral" → "spectral workload analysis v0.6.25" in `workload_routing/defaults.rs`
- AUDITED: 0 production files >800L, 0 production mocks outside cfg(test), 0 TODO/FIXME/HACK, 0 clippy warnings, deny clean
- CONFIRMED: FECS GR context init is joint with hotSpring — `init_gr_context()` API ready, awaiting method entries from hotSpring experiments
- METRICS: 81 JSON-RPC methods (direct), 8,841 lib tests, 0 clippy warnings, deny clean

### Session S260 (May 14, 2026) — hotSpring Sovereign Compute Trio Evolution Response

hotSpring May 14 audit response: health RPC surface, Kepler dispatch wiring, FECS GR context init.

- ADDED: `health.version` JSON-RPC endpoint — returns session, version, build hash, service name for post-upgrade verification
- ADDED: `health.drain` JSON-RPC endpoint — sets drain flag, clears readiness, rejects new dispatches for zero-disruption upgrades
- ADDED: Semantic aliases `ember.health.version`, `sovereign.health.version`, `ember.health.drain`, `sovereign.health.drain`
- EVOLVED: `NvVfioComputeDevice::open_vfio()` — branches on `PageTableFormat::V1TwoLevel` (Kepler) to use `VfioChannel::create_kepler` with GK104 doorbell instead of Volta-only `NOTIFY_CHANNEL_PENDING`
- EVOLVED: `VfioDispatchState::submit_pushbuffer()` — generation-aware doorbell via `DoorbellKind` enum (Usermode vs Gk104)
- EVOLVED: `try_vfio_nvidia()` factory — recognizes Kepler `NoAcr` devices, marks them compute-ready without warm FECS
- ADDED: `NvVfioComputeDevice::init_gr_context()` — submits GR context init method entries via pushbuffer for warm-caught Volta+ GPUs
- ADDED: `draining` state to `JsonRpcHandler` for graceful shutdown coordination
- METRICS: 81 JSON-RPC methods (direct), 8,841 lib tests, 0 clippy warnings, deny clean

### Session S259 (May 13, 2026) — Universal Sovereign Dispatch: Last Mile

hotSpring last-mile audit response: VFIO IPC surface, QMD-based dispatch, socket permissions.

- ADDED: `device.vfio.open` JSON-RPC endpoint — opens VFIO device by BDF, returns capabilities and status
- ADDED: `device.vfio.roundtrip` JSON-RPC endpoint — alloc→upload→dispatch→sync→readback in one call with `job_id`
- ADDED: Semantic aliases `ember.vfio.open`, `ember.vfio.roundtrip` for device.vfio.* endpoints
- EVOLVED: `NvVfioComputeDevice::dispatch()` — raw pushbuffer → QMD-based compute launch (shader upload → CBUF descriptor table → driver constants → QMD build → PushBuf init+dispatch → GPFIFO submit)
- EVOLVED: `try_vfio_nvidia()` factory — now calls `open_vfio()` after warm FECS detection, devices returned dispatch-ready
- FIXED: tarpc socket hardcoded `0o600` → reads `TOADSTOOL_SOCKET_MODE` env var (matches JSON-RPC socket behavior)
- ADDED: `NvVfioComputeDevice.sm` field for generation-aware QMD version selection
- ADDED: `resolve_binary_param`, `resolve_workgroup_size`, `resolve_buffers` → `pub(super)` for VFIO handler reuse
- METRICS: 79 JSON-RPC methods, 8,837 lib tests, 0 clippy warnings, deny clean

### Session S258 (May 13, 2026) — PBDMA Dispatch Wiring

hotSpring evolution audit response: PBDMA dispatch plumbed through ComputeDevice trait.

- WIRED: `NvVfioComputeDevice::alloc()` — DMA buffer allocation with page-aligned IOVA management (0x20000+ range)
- WIRED: `NvVfioComputeDevice::free()` — DMA buffer deallocation via handle map
- WIRED: `NvVfioComputeDevice::upload()` — host-to-GPU DMA buffer copy via `as_mut_slice()`
- WIRED: `NvVfioComputeDevice::readback()` — GPU-to-host DMA buffer read via `as_slice()`
- WIRED: `NvVfioComputeDevice::dispatch()` — pushbuffer submission via GPFIFO + doorbell (NOTIFY_CHANNEL_PENDING)
- WIRED: `NvVfioComputeDevice::sync()` — USERD GP_GET polling until GP_PUT match + inflight cleanup
- ADDED: `NvVfioComputeDevice::open_vfio()` — opens VfioDevice, maps BAR0, creates VfioChannel (warm/cold), allocates GPFIFO ring + USERD page
- ADDED: `VfioDispatchState` — holds device/bar0/channel/DMA backend/buffer map/GPFIFO state for live dispatch
- ADDED: 3 new tests (pushbuffer validation, handle not-found, vfio open state check)
- UPDATED: 2 existing tests to match new FECS→VFIO two-stage gate behavior
- METRICS: 77 JSON-RPC methods, 8,837 lib tests, 0 clippy warnings, deny clean

### Session S257 (May 13, 2026) — Deep Debt Sweep

- FIXED: `graph_types/nodes.rs` `#[allow(clippy::float_cmp)]` trailing comment → `reason = "..."` form (last policy violation)
- AUDITED: 0 production files >800L, 0 `#[allow]` without reason, 0 production unwrap, 0 async-trait, 0 Box<dyn Error> in signatures

### Session S256 (May 13, 2026) — FECS Warm-State Init + HALTED Bit Fix

hotSpring compute trio audit response: warm FECS detection wired into NvVfioComputeDevice.

- ADDED: `NvVfioComputeDevice::probe_warm_fecs()` — BAR0 probe for warm-preserved FECS state (PMC_ENABLE + CPUCTL HALTED + MAILBOX0)
- ADDED: VFIO path in `create_cylinder_device_factory()` — detects vfio-pci bound NVIDIA GPUs and attempts warm FECS detection
- FIXED: CPUCTL HALTED bit 0x10 → 0x20 in `mmio.rs` and `firmware.rs` (bit 4 is HRESET, bit 5 is HALTED)
- ADDED: 2 tests for warm FECS gate behavior (alloc + dispatch pass FECS gate when warm)
- FIXED: Duplicate doc comment on `probe_capabilities`
- METRICS: 77 JSON-RPC methods, 8,834 lib tests, 0 clippy warnings, deny clean

### Session S255 (May 13, 2026) — hotSpring S243 Audit Response

Response to hotSpring compute trio audit (written at S243, most items resolved in S245–S254).

- ADDED: `ember.swap` → `device_swap` semantic alias (hotSpring GlowplugClient compat)
- ADDED: `sovereign.boot` → `device_swap` semantic alias (hotSpring GlowplugClient compat)
- FIXED: USERD_TARGET NEXT_STEPS entry — encoding is in toadStool-cylinder, not blocked on coralReef
- FIXED: Method count 74 → 77 across all current-state docs (README, CONTEXT, NEXT_STEPS, DEBT, DOCUMENTATION)
- FIXED: VFIO PBDMA dispatch blocker description — FECS compute context init, not coralReef
- ADDED: Audit response handoff `HOTSPRING_TOADSTOOL_S243_AUDIT_RESPONSE_S255_MAY13_2026.md`
- METRICS: 77 JSON-RPC methods, 8,832+ lib tests, 0 clippy warnings, deny clean

### Session S254 (May 13, 2026) — Phase D Factory + NvVfioComputeDevice

primalSpring glacial debt audit response: Phase D local dispatch wired, NV VFIO skeleton created.

- ADDED: `create_cylinder_device_factory()` — BDF → sysfs DRM → driver → `ComputeDevice` (AMD live, NV FECS-gated)
- ADDED: `NvVfioComputeDevice` implementing `ComputeDevice` trait — cold/warm FECS gating, BOOT0 → SM → generation caps
- WIRED: `LocalDeviceFactory` registered at `DispatchHandler` construction — `local_dispatch: true` in capabilities
- ADDED: BDF → render node resolution via sysfs for Phase D dispatch routing
- METRICS: 77 JSON-RPC methods, 8,832+ lib tests, 0 clippy warnings, deny clean

### Session S253 (May 13, 2026) — Phase C Complete + Deep Debt Sweep

Post-excision trio alignment: all Phase C blocking items resolved after coralReef Sprint 9 diesel engine deletion.

- EVOLVED: `VfioResourceHandle.vfio_fd` from `Option<i32>` to `Option<OwnedFd>` — RAII fd ownership, `BorrowedFd` accessor
- EVOLVED: SwapOrchestrator quiesce/persist/restore from stubs to real implementations — polls `gpu_busy_percent`, persists state JSON, verifies post-swap personality
- ADDED: `toadstool device swap|list|status|warm` CLI subcommands (coralctl parity)
- ADDED: `DeviceCommand` enum with swap, list, status, warm variants
- EVOLVED: 5 `CORALREEF_*` env vars deprecated with `TOADSTOOL_*` primaries + deprecation warnings (`SYSFS_ROOT`, `PROC_ROOT`, `DATA_DIR`, `DRI_RENDER_PREFIX`, `EMBER_SOCKET`, `EMBER_GATE`)
- EVOLVED: Ember socket path `coral-ember-{family}.sock` → `toadstool-ember-{family}.sock`
- FIXED: `DEFAULT_BIND_ADDR` aligned to `127.0.0.1` (was `0.0.0.0`, conflicting with `BIND_ADDRESS_DEFAULT`)
- EVOLVED: 13 `#[allow(deprecated)]` → `#[expect(deprecated, reason)]` across 6 files
- METRICS: 74 JSON-RPC methods (direct), 8,827 lib tests, 0 clippy warnings, deny clean

### Session S252 (May 13, 2026) — Diesel Engine Migration Batch 1–2 + Deep Debt

Diesel Engine Migration from coral-ember/glowplug into toadStool-native handlers.

- ADDED: `device.swap` JSON-RPC handler — swap GPU to arbitrary target personality via `SwapOrchestrator`
- ADDED: `device.warm_catch` JSON-RPC handler — detect warm GPU state via PMC_ENABLE sysfs probe
- ADDED: `mmio.read32` / `mmio.write32` / `mmio.batch` / `mmio.pramin.read32` / `mmio.bar0.probe` / `mmio.falcon.status` — 6 MMIO/Falcon RPC handlers
- ADDED: `SysfsBar0Rw` — read-write sysfs BAR0 mmap in `toadstool-cylinder`
- ADDED: `TOADSTOOL_RUN_DIR` env var and `run_dir()` helper for `/run/toadstool/` socket tree
- ADDED: `DeviceSwapResult` / `DeviceSwapStep` structured response types
- ADDED: `read_pci_config_u32()` safe sysfs config space reader
- ADDED: `ember.mmio.*` / `ember.bar0.probe` / `ember.falcon.status` semantic aliases
- ADDED: mmio capability group in `capabilities.list`
- ADDED: Wire L3 cost entries for all 8 new methods
- EVOLVED: 7 `#[allow(deprecated)]` → `#[expect(deprecated, reason)]` across 7 files
- EVOLVED: `OnceLock` capability cache in `query_local_capabilities()` — GPU enumeration runs once per process
- FIXED: `test_with_default_timeout_failure` 5s → 10ms (was blocking test suite)
- METRICS: 74 JSON-RPC methods (direct), 8,827 lib tests, 0 clippy warnings

### Session S251 (May 13, 2026) — hotSpring Sovereign Compute Evolution Pass (C1–C7)

7 gaps resolved from hotSpring hardware validation audit.

- ADDED: Full buffer lifecycle (alloc→upload→dispatch→sync→readback→free) in `try_local_dispatch`
- ADDED: `shader.dispatch` Phase D integration (local dispatch before coral_client fallback)
- ADDED: `ember.reacquire` JSON-RPC handler
- ADDED: `device.list` / `device.status` / `device.reacquire` semantic aliases
- EVOLVED: Dispatch capabilities `ember.phase` from "B" to "D" with `local_dispatch` status
- EVOLVED: `GspBridge` / `StubGspBridge` documentation with hotSpring FECS readback context
- METRICS: 8,809 lib tests, 0 clippy warnings

### Session S250 (May 12, 2026) — Pass 12-14 + Deep Debt

Phase C Batch 5–7 absorption, Phase D local dispatch, `toadstool.validate`.

- ADDED: Phase C Batch 5 — VFIO channel orchestration (devinit, glowplug, HBM2, diagnostics)
- ADDED: Phase C Batch 6 — sovereign_init/stages, falcon_pio
- ADDED: Phase C Batch 7 — bar0, probe, GspBridge trait boundary
- ADDED: Phase D — local dispatch cutover (`try_local_dispatch` with `ComputeDevice`)
- ADDED: `toadstool.validate` Tier 2 Science API method
- ADDED: `pcie.rs` `GpuTarget` local adapter
- EVOLVED: Legacy primal env vars to `#[deprecated(note = "...")]`
- EVOLVED: `StubRuntimeEngine` / `NoopCloudProvider` / `NoopCryptoProvider` documented as null-objects
- EVOLVED: `DEFAULT_SCAN_SUBNET` → `TOADSTOOL_SCAN_SUBNET` env var lookup
- EVOLVED: `NO_HISTORY_SENTINEL_SECS = 999` → `Duration::MAX`
- METRICS: 520 cylinder tests, 8,704+ lib tests, 0 clippy warnings

### Session S249 (May 12, 2026) — Deep Debt: Duration Constants + Deprecated Cleanup

Full-spectrum deep debt audit and cleanup. Extracted ~55 Duration literal constants
across CLI network configurator defaults (35 constants covering proxy timeouts, mTLS
rotation, service discovery, connection pooling, retry, DNS, audit retention, canary/
blue-green/traffic, health monitoring, circuit breaker), monitoring alerting rules (4
constants), daemon config defaults (4 constants), ecosystem discovery/registry/adapters,
executor lifecycle/display, ember AMD hwmon polling, and nvpmu power manager PMC
settle/poll timers.

Removed 3 vestigial `#[allow(deprecated)]` attributes from CLI specialized template
modules (infrastructure, custom, ML/science) — deprecated usage had already been
migrated, so the suppression was dead. Confirmed all unsafe blocks in hw-safe, nvpmu,
and display are legitimate hardware FFI with SAFETY documentation. No production files
over 800 lines, all mocks properly test-gated, no `todo!()`/`panic!()` in production,
no `println!` regressions, `cuda` feature fully removed from code.

#### Changes

- **Duration constants**: Extracted ~55 hardcoded `Duration` literals into named
  constants across 14 production files
- **Deprecated cleanup**: Removed dead `#[allow(deprecated)]` from 3 CLI template files
- **Code quality**: Zero clippy warnings (`-D warnings`), 8,704 tests passing

### Session S248 (May 12, 2026) — Phase C Batch 4: VFIO Foundation Absorption + Deep Debt

Phase C VFIO absorption. Absorbed 40 files from `coral-driver/src/vfio/` into
`toadstool-cylinder`: kernel ABI types (`repr(C)` structs, VFIO/iommufd ioctls),
VFIO ioctl wrappers (group/device/container ops), DMA buffer allocation with
IOMMU mapping, PCI sysfs discovery (`PciDeviceInfo`, config space parse, power
management D0-D3 transitions), device open/mmap/BAR mapping, BAR0 cartography
(register classification, region scanning), fork-isolated MMIO reads/writes,
MSI/MSI-X IRQ setup, vendor GPU metal identification (AMD Vega, NVIDIA Volta),
memory topology, sovereign init types, ember client/gate for fd passing.

Resolved the single `gsp` dependency: `RegisterAccess` trait and `ApplyError`
enum recreated locally in `vfio/device/mapped_bar.rs` (identical interface,
no coupling to coralReef's firmware module). `HBM2TrainingError` variant in
`SovereignStagesError` simplified to `String` wrapper (training module stays
in coralReef for now).

Parallel deep debt sweep: ~10 more Duration constants extracted across edge
discovery, server statistics, container registry, monitoring reporting, and
orchestration policy.

#### Changes

- **Phase C Batch 4 — VFIO foundation**: `types.rs` (kernel ABI structs, ioctl
  opcodes), `ioctl.rs` (VFIO ioctl wrappers), `dma.rs` (DmaBuffer, IOMMU mapping),
  `cache_ops.rs` (x86 cache flush/fence), `isolation.rs` (fork-isolated MMIO),
  `irq.rs` (MSI/MSI-X eventfd), `pci_config.rs` (PM capability shim)
- **Phase C Batch 4 — PCI discovery**: 7 files — sysfs PCI enumerate, config space
  parse, power management (D0/D3 transitions), device info, vendor detection
- **Phase C Batch 4 — Device layer**: 7 files — `VfioDevice`, `MappedBar` (with
  local `RegisterAccess` trait), `DmaBackend`, bus master, device open, runtime
- **Phase C Batch 4 — BAR/Vendor**: `bar_cartography.rs` (register classification),
  `gpu_vendor.rs` (GpuMetal trait), `amd_metal.rs` (Vega), `nv_metal/` (Volta detection)
- **Phase C Batch 4 — Memory + Init**: `memory/` (topology, regions, core), `sovereign_types.rs`,
  `sysfs_bar0.rs`, `ember_client.rs`, `ember_gate.rs`
- **gsp boundary resolved**: `RegisterAccess`/`ApplyError` recreated locally in cylinder,
  decoupling VFIO device layer from coralReef's GSP firmware module
- **Duration constant extraction**: edge discovery (4 timeouts), server stats interval,
  container pull timeout, monitoring CPU sample window, orchestration policy sentinel,
  Arduino serial read timeout
- **Tests**: 8,704 lib-only passing (up from 8,583), 415 cylinder tests, zero clippy warnings

### Session S247 (May 12, 2026) — Phase C Batch 3: NVIDIA Backend Absorption + Deep Debt

Phase C absorption continues. Absorbed the complete NVIDIA hardware module suite into
`toadstool-cylinder`: GPU identity probing (sysfs PCI vendor/device ID mapping, SM
architecture detection, firmware inventory), generation profiles (QMD versions, launch
methods, completion strategies for Volta through Blackwell), pushbuf command stream
encoding, nouveau DRM ioctls (GEM create/mmap, VM init/bind, exec submit, syncobj,
diagnostics), and QMD compute queue descriptors (per-SM-version builders for v2.1/2.2/2.3/
3.0/5.0, bitfield encoding, CBUF binding, driver constant layout). Note: `bar0.rs` and
`probe.rs` deferred (depend on `gsp` firmware modules which stay in coralReef). Deep debt
sweep: ~30 more hardcoded Duration literals extracted to named constants across 15 files
(discovery, backoff, timeouts, cache TTLs, monitoring retention, crypto validation).

#### Changes

- **Phase C Batch 3 — NV identity**: GPU identity probing via sysfs (PCI vendor/device
  tables, SM architecture mapping), chip name/variant lookup, boot0-to-SM translation,
  nouveau firmware inventory (`/lib/firmware/nvidia/`), PCI vendor constants
- **Phase C Batch 3 — NV generation**: Per-GPU-generation profiles (QmdVersion, LaunchMethod,
  CompletionStrategy, BootStrategy, PageTableFormat) for SM50 through SM120+
- **Phase C Batch 3 — NV pushbuf**: Pushbuf command stream builder with compute class IDs
  (Volta/Turing/Ampere+) and method constants (SET_OBJECT, PCAS, memory windows)
- **Phase C Batch 3 — NV ioctl**: Nouveau DRM ioctl layer — GEM create/mmap, VM init/bind/
  unmap, exec submit with syncobj signaling, diagnostic helpers
- **Phase C Batch 3 — NV QMD**: Compute queue descriptor encoding with per-SM-version
  builders (v2.1/2.2/2.3/3.0/5.0), bitfield layout, CBUF binding, driver constants.
  QMD encoding absorbs into toadStool; values sourced from coralReef compile metadata
- **NV VA constants**: `NV_KERNEL_MANAGED_ADDR` and `NV_USER_VA_START` placed in cylinder
  `nv/mod.rs` for VM initialization
- **Duration constant extraction**: ~30 literals extracted across discovery_defaults.rs,
  primal_discovery.rs, capability_discovery, runtime_discovery, primal_discovery_mdns,
  backends.rs, modern_utils.rs, glowplug/swap.rs, launcher.rs, wasm.rs, native.rs,
  runtime_bridge.rs, wasm/config.rs, python/lib.rs, monitoring/types.rs, client/core.rs,
  ecosystem_network.rs, config_builder.rs, crypto validators
- **Tests**: 8,583 lib-only passing (up from 8,430), 294 cylinder tests, zero clippy warnings

### Session S246 (May 12, 2026) — Phase C Batch 2: MMIO + AMD Backend Absorption + Deep Debt

Phase C absorption continues. Absorbed MMIO foundation (`mmio.rs` volatile register access,
`mmio_region.rs` RAII mmap wrapper) and the complete AMD GPU backend (6 modules: `mod.rs`
AmdDevice with ComputeDevice trait impl, `ioctl.rs` pure Rust DRM ioctl definitions,
`pm4.rs` PM4 command buffer construction, `gem.rs` GEM buffer management, `generation.rs`
per-generation profiles GFX9-12, `shader_binary.rs` ELF format detection). Parallel deep
debt sweep: 6 more hardcoded Duration literals extracted to named constants across 4 files
(config defaults, discovery engine, GPU scheduler, performance predictor). Full audit
confirmed: zero production files >800L, all 46 unsafe blocks SAFETY-documented, all
production mocks gated behind `test-mocks` feature, zero production println/eprintln.

#### Changes

- **Phase C Batch 2 — MMIO foundation**: `mmio.rs` (VolatilePtr<T> for safe volatile
  register access), `mmio_region.rs` (MmioRegion RAII wrapper with bounds-checked u32
  read/write). Both modules are `pub(crate)` — used by VFIO/NV backends in future batches
- **Phase C Batch 2 — AMD backend absorbed**: Complete amdgpu DRM backend (6 files, ~2800
  lines). `AmdDevice` implements `ComputeDevice` trait. Pure Rust ioctl definitions for
  GEM create/mmap/VA, context management, BO list, CS submit, fence wait, HW IP query.
  PM4 command buffer generation for GFX9-12. AMDGPU ELF shader binary detection and
  metadata extraction. Per-generation profiles (GCN5 Vega, RDNA2, RDNA3, RDNA4)
- **Duration constant extraction**: `config_utils/defaults.rs` (3 constants),
  `discovery_engine/mod.rs` (2 constants), `gpu/scheduler.rs` (1 constant),
  `performance/implementation/mod.rs` (2 constants)
- **Tests**: 8,430 lib-only passing (up from 8,349), 141 cylinder tests, zero clippy warnings

### Session S245 (May 12, 2026) — Phase C Begins: toadstool-cylinder Crate + Deep Debt Sweep

Phase C absorption initiated. Created `toadstool-cylinder` crate as the sovereign hardware
driver layer, absorbing coral-driver's foundational modules: DRM render node enumeration
(`drm.rs`), sysfs/procfs path helpers (`linux_paths.rs`), vendor-agnostic hardware
capabilities (`hardware.rs`), driver error types (`error/`), and the `ComputeDevice` trait
with `BufferHandle`, `MemoryDomain`, `DispatchDims`, `ShaderInfo` types. Environment
variables evolved from `CORALREEF_*` to `TOADSTOOL_*` with backward compatibility fallback.
Parallel deep debt sweep: last production `println!` migrated to `tracing`, 10 more
hardcoded `Duration` literals extracted to named constants.

#### Changes

- **New crate: `toadstool-cylinder`**: Phase C absorption target. Absorbs hardware lifecycle
  modules from `coral-driver` following wire-only principle (no shared Rust crate, JSON-RPC
  IPC between primals). 60 tests passing, zero clippy warnings
- **Foundation layer absorbed**: `drm.rs` (DRM ioctl interface, `MappedRegion`, render node
  enumeration), `linux_paths.rs` (sysfs/procfs path helpers with `TOADSTOOL_*` env vars),
  `hardware.rs` (`Vendor`, `MemoryType`, `WaveSize`, `CompletionStyle`, `HardwareCapabilities`),
  `error/` (`DriverError`, `PciDiscoveryError`, `ChannelError`, `DevinitError`,
  `SovereignStagesError`), `ComputeDevice` trait
- **Deep debt: println!→tracing**: Last production `println!` in `testing/properties/runner.rs`
  migrated to `tracing::warn!` with structured fields
- **Duration constant extraction**: `infant_discovery/config.rs` (3 constants:
  `DEFAULT_CACHE_TTL_SECS`, `DEFAULT_DISCOVERY_TIMEOUT_SECS`, `DEFAULT_RETRY_DELAY_SECS`),
  `runtime/gpu/config.rs` (7 constants: `DEFAULT_DISCOVERY_TIMEOUT_SECS`,
  `DEFAULT_MAX_EXECUTION_TIME_SECS`, `DEFAULT_MONITORING_INTERVAL_SECS`,
  `DEFAULT_METRICS_RETENTION_SECS`, `DEFAULT_REBALANCE_INTERVAL_SECS`,
  `DEFAULT_CACHE_TTL_SECS`, `DEFAULT_CHECKPOINT_INTERVAL_SECS`)
- **Workspace**: `rustix` added as workspace dependency for cylinder's DRM ioctl layer
- **Tests**: 8,349 lib-only passing (up from 8,289), zero clippy warnings

### Session S244 (May 12, 2026) — Deep Debt: println→tracing, Duration Constants, Test Coverage, Clippy Fixes

Continued deep debt sweep across server, distributed, integration, and neuromorphic
crates. Migrated remaining production `println!` in cross-substrate-validation benchmark
to structured `tracing::info!`. Extracted 15+ hardcoded `Duration` literals to named
constants across 9 files. Added async test coverage for `GlowPlugClient::reacquire()` and
`swap_device_orchestrated()`. Fixed new clippy lints (`bool_to_int_with_if`,
`unchecked_time_subtraction`).

#### Changes

- **Benchmark println!→tracing**: `comprehensive_benchmark.rs` `run_comprehensive_benchmark()`
  and `print_results_summary()` migrated from `println!` to structured `tracing::info!` with
  fields. Helper functions `format_time` and `truncate` moved to test-only scope
- **Duration constant extraction**: Named constants in `server/tarpc_server/executor.rs`
  (`CPU_USAGE_SAMPLE_WINDOW`), `distributed/cloud/federation/discovery.rs`
  (`PROBE_TIMEOUT_TEST`, `PROBE_TIMEOUT_PROD`), `distributed/coordination/discovery/core.rs`
  (`CPU_USAGE_SAMPLE_WINDOW`), `distributed/universal/adapter.rs`
  (`DEFAULT_REQUEST_TIMEOUT_SECS`), `integration/protocols/config.rs` (6 constants),
  `integration/protocols/client/health.rs` (`HEALTH_PROBE_TIMEOUT_SECS`),
  `integration/protocols/transport.rs` (`BINARY_HANDSHAKE_TIMEOUT`, cfg-gated),
  `integration/protocols/bear_dog/client.rs` (`AUDIT_FLUSH_INTERVAL_SECS`),
  `integration/storage/config.rs` (3 constants), `integration/security/seed.rs`
  (`DEFAULT_SEED_FRESHNESS`), `integration/primals/manager.rs` (3 constants)
- **GlowPlugClient test coverage**: Added `reacquire_returns_bdf`, `swap_device_orchestrated_returns_boot_result`,
  `orchestrator_accessible`, `read_current_driver_nonexistent_device` async/sync tests
- **Clippy fixes**: `bool_to_int_with_if` in `resource_validator/analysis.rs`,
  `unchecked_time_subtraction` in `coordination/discovery/registry.rs`
- **Tests**: 8,289 lib-only passing (up from 8,285), zero clippy warnings

### Session S243 (May 12, 2026) — Vestigial Cleanup: Legacy swap_device Removal, Capabilities Enhancement, Phase C Readiness

Removed legacy synchronous `swap_device()` from `GlowPlugClient` (zero external
callers — orchestrator is the sole production path). Evolved `reacquire()` to use
`SwapOrchestrator`. Added `render_node` and `device_id` to DRM GPU output in
`compute.dispatch.capabilities` for Phase C readiness. Removed stale `cuda` keyword
from GPU crate manifest. Dead code cleanup: `EmberSwapResult`, `find_driver_unbind_path`.

#### Changes

- **Legacy `swap_device()` removed**: `GlowPlugClient::swap_device()` (synchronous
  sysfs writes) had zero callers from JSON-RPC handlers. `reacquire()` evolved from
  calling legacy sync path to using `swap_device_orchestrated()` (full 7-step lifecycle).
  Dead code removed: `EmberSwapResult` struct, `find_driver_unbind_path` helper
- **`compute.dispatch.capabilities` enhanced**: DRM GPU objects now include `render_node`
  (e.g. `/dev/dri/renderD128`) and `device_id` fields — prepares for Phase C where
  coralReef's `enumerate_render_nodes()` cuts over to toadStool IPC
- **`cuda` keyword removed**: Stale `"cuda"` removed from `toadstool-runtime-gpu`
  Cargo.toml keywords (replaced with `"hardware"`). Zero `cfg(feature = "cuda")` gates
  remain in any `.rs` file
- **`SwapExecutor` visibility confirmed**: `pub trait SwapExecutor` with `pub use` from
  crate root — correct for downstream test mocking. No changes needed
- **Phase C recon complete**: coral-driver source tree mapped (100+ files: vfio/, amd/,
  nv/, drm.rs, hardware.rs, error.rs). Dependencies: bytemuck, rustix, serde, thiserror,
  tracing. No dependency on coral-reef compiler crate. gsp/ and intel/ confirmed as
  coralReef-retained modules
- **Tests**: 8,285 lib-only passing, zero clippy warnings

### Session S242 (May 12, 2026) — Deep Debt: println→tracing, Magic Constants, Coverage, Dependency Cleanup

Comprehensive sweep: migrated last `println!` in library code to structured
`tracing`, extracted 20+ hardcoded `Duration` literals to named constants across
core crates, added direct `ContiguousBytes` tests for hw-safe coverage gap,
cleaned orphan pyo3 workspace refs in Python crate manifest.

#### Changes

- **auto_config `SystemSummary::display()` → `tracing::info!`**: Last remaining
  `println!` in library code (outside CLI/bin) migrated to structured tracing
  with cpu, memory, gpu, storage, performance, services fields
- **Magic constant extraction**: 20+ raw `Duration::from_secs/millis` literals
  replaced with named constants across:
  - `biomeos_integration/types/resources.rs` — health check defaults
  - `runtime_discovery/config.rs` — discovery interval/timeout
  - `security_hardening/rate_limiter.rs` — `SECS_PER_DAY`
  - `performance_hardening/types.rs` — cleanup, sampling, timeout, pool defaults
  - `server/resource_estimator/estimator.rs` — per-operation duration estimates
- **ContiguousBytes direct tests**: 5 new tests for hw-safe's unsafe trait:
  `as_bytes_returns_correct_content`, `as_bytes_mut_allows_modification`,
  `empty_region_returns_empty_slice`, `empty_region_mut_returns_empty_slice`,
  `raw_len_matches_as_bytes_len`
- **Python crate Cargo.toml**: Removed orphan `pyo3 = { workspace = true }` and
  `pyo3-asyncio = { workspace = true }` refs (workspace deps already deleted per
  ecoBin v3.0); dormant `python-embedded` feature documented
- **Tests**: 8,286 lib-only passing (+5 hw-safe), zero clippy warnings

### Session S241 (May 12, 2026) — Deprecated Stub Removal, Coverage Expansion, Phase C Planning

Removed deprecated `CudaBackend` / `CudaComputeResource` stubs (zero callers confirmed
workspace-wide). Enhanced `SwapOrchestrator` test coverage with 3 new tests covering
previously-untested branches (failing `release` → `Skipped` step, unhealthy swap observation
→ `Failed` health check, boot failure propagation). Created Phase C coral-driver split
plan documenting hardware-lifecycle vs compiler-pipeline module boundaries.

#### Changes

- **`cuda_impl` removed entirely**: Deprecated stubs (`CudaBackend`, `CudaComputeResource`)
  and their re-exports deleted — zero callers outside the 2-file stub; migration guidance
  preserved in `backends/mod.rs` doc comments pointing to `gpu.dispatch.cuda` capability IPC
- **SwapOrchestrator coverage expanded**: 3 new tests:
  - `orchestrate_swap_release_failure_is_non_fatal` — verifies `release` errors produce
    `StepStatus::Skipped` (not abort)
  - `orchestrate_swap_unhealthy_device_fails_at_health_step` — verifies `obs.success == false`
    produces `Failed` health check step
  - `execute_boot_with_unhealthy_swap_reports_failure` — verifies boot failure propagation
- **Phase C split plan**: Created `PHASE_C_CORAL_DRIVER_SPLIT_PLAN.md` handoff documenting
  which `coral-driver` modules are hardware-lifecycle (toadStool absorbs) vs compiler-pipeline
  (coralReef retains). VFIO, DRM enum, AMD GEM/PM4, NVIDIA BAR0/pushbuf/QMD → toadStool;
  GSP firmware, Intel skeleton, compiler IR → coralReef
- **Discovery timeout audit**: Confirmed `DEFAULT_DISCOVERY_TIMEOUT_SECS` (5s) is per-source
  (not global), and GPU sysfs scan is synchronous — no timeout issue for multi-GPU
- **Tests**: 8,281 lib-only passing (65 glowplug, +3 new), zero clippy warnings

### Session S240 (May 12, 2026) — Deep Debt Sweep: Test Refactor, println→tracing, Hardcoded Constants

Comprehensive audit and cleanup across the workspace. Smart-refactored the last
remaining >800-line production test file, migrated remaining `println!` to
structured `tracing`, and extracted inline magic numbers to named constants.

#### Changes

- **Smart refactor `execution/tests.rs`**: Split 831-line monolithic test file
  into `tests/` directory with 4 submodules (`native.rs`, `wasm.rs`, `primal.rs`,
  `biome_os.rs`) + shared `mod.rs` helpers. Mirrors production module structure.
  All 17 execution tests pass unchanged
- **neurobench-runner println→tracing**: `BenchmarkResult::print_summary()` now
  uses `tracing::info!` with structured fields (accuracy, throughput, latency
  percentiles, power, energy, samples) instead of raw `println!`
- **DiscoveryEngine named constant**: Extracted inline `Duration::from_secs(5)`
  timeout to `DEFAULT_DISCOVERY_TIMEOUT_SECS` constant in both `with_defaults()`
  and `new()` constructors
- **Audit confirmations**: All `btsp/framing.rs` `.expect()` calls are
  `#[cfg(test)]`-only. `StubRuntimeEngine` is architecturally correct sentinel
  (not a mock). Deprecated `CudaBackend` stubs properly annotated. Zero
  production `unreachable!()`. Zero production TODO/FIXME/HACK/XXX. All 46
  `unsafe` blocks have SAFETY comments and are correctly contained in hw
  boundary crates
- **Tests**: 8,278 lib-only passing, zero clippy warnings, zero new debt

### Session S239 (May 12, 2026) — Wave 8 Phase B: Glowplug Absorption

Absorbed `coral-glowplug`'s sovereign boot, swap orchestration, and personality
management into toadStool. EmberClient cross-process IPC pattern replaced by
toadStool-internal `SwapOrchestrator<SysfsSwapExecutor>`. GpuPersonality unified
with NvidiaOracle and Akida variants.

#### Changes

- **Boot types absorbed**: Created `crates/core/glowplug/src/boot.rs` with
  `BootResult`, `BootStep`, `StepStatus` — portable data types from
  `coral-glowplug::sovereign`
- **SwapOrchestrator execution**: Implemented `orchestrate_swap()` (7-step
  lifecycle: quiesce → persist → drop → delegate → reacquire → restore → health)
  and `execute_boot()` on `SwapOrchestrator<E>`
- **SysfsSwapExecutor**: First production `SwapExecutor` — performs PCI driver
  unbind/rebind via sysfs writes. Replaces `EmberClient::swap_device` cross-process
  IPC. Error types: `NotPciBdf`, `SysfsWrite`, `BindFailed`
- **GpuPersonality unified**: Added `NvidiaOracle { module_name }` and `Akida`
  variants. `GpuPersonalityRegistry` handles `nvidia_oracle_*` prefix matching
  and `akida`/`akida-pcie` aliases. Akida capabilities: `["neuromorphic", "inference"]`
- **GlowPlugClient integration**: `GlowPlugClient` now wraps
  `SwapOrchestrator<SysfsSwapExecutor>`. New `swap_device_orchestrated()` for
  lifecycle-managed swaps. `orchestrator()` accessor exposed
- **Capabilities Phase B**: `compute.dispatch.capabilities` response updated
  from `ember.phase: "A"` to `ember.phase: "B"`, added `glowplug` section with
  `orchestrator`, `lifecycle_steps`, `personalities` array
- **Tests**: 62 glowplug crate tests (all new boot + orchestration + sysfs tests),
  117 dispatch tests (2 new Phase B capability tests), 8,278 total lib-only passing

### Session S238 (May 11, 2026) — Deep Debt Sweep: Magic Numbers, println→tracing, deny.toml, JH-2 Audit

Consolidated 20+ duplicated magic numbers across `distributed/`, `runtime/container/`,
`runtime/edge/`, and `types/resources/host_config.rs` into named constants. Created
`crate::common::defaults` module with shared distributed subsystem defaults. Migrated
`akida-models` zoo `println!` to structured `tracing`. Fixed stale `deny.toml` comments
about `ring` absence. Audited and confirmed JH-2 envelope enforcement is already complete
across all dispatch paths (submit, shader, pipeline).

#### Changes

- **Distributed defaults module**: Created `crates/distributed/src/common/defaults.rs` with
  `DISCOVERY_TIMEOUT_MS`, `HEALTH_CHECK_INTERVAL_SECS`, `HEALTH_CHECK_INTERVAL_MS`,
  `STARTUP_TIMEOUT_MS`, `FAILOVER_THRESHOLD`, `MAX_RETRIES`, `CIRCUIT_BREAKER_THRESHOLD`,
  `MAX_HOSTING_DEPTH`, `SHARING_RATIO`, `PRIORITY_BOOST` — replaces 20+ bare literals
- **Security/crypto/coordination configs**: `discovery_timeout_ms: 5000` → `DISCOVERY_TIMEOUT_MS`,
  `health_check_interval_secs: 30` → `HEALTH_CHECK_INTERVAL_SECS` across 3 config structs
- **Coordinator simplification**: `core::coordinator.rs` replaced 11-line inline
  `CoordinationConfig { ... }` with `CoordinationConfig::default()`
- **Scheduler defaults**: `max_depth`, `health_check_interval_ms`, `failover_threshold`,
  `max_retries`, `circuit_breaker_threshold`, `sharing_ratio`, `priority_boost` all extracted
- **Container port policy**: `8000–8999` / `3000–3999` → `APP_PORT_RANGE_*` / `DEV_PORT_RANGE_*`
- **Container resource limits**: `512 MB`, `1000 millicores`, `3600s`, `100 MB/s` →
  `DEFAULT_MEMORY_MB`, `DEFAULT_CPU_MILLICORES`, `DEFAULT_EXECUTION_SECS`, `DEFAULT_IO_MBPS`
- **Image cache config**: `5120 MB`, `3600s` → `DEFAULT_CACHE_SIZE_MB`, `DEFAULT_CLEANUP_INTERVAL_SECS`
- **Host config defaults**: Port range `(8000, 9000)` → `DEFAULT_PORT_MIN/MAX`, startup/health
  timeouts → shared defaults, resource limits → `DEFAULT_CPU_CORES/MEMORY_GB/STORAGE_GB/BANDWIDTH_MBPS`
- **Edge runtime config**: `30s`, `100 devices`, `5000ms` → named constants on `EdgeRuntimeConfig`
- **akida-models zoo**: `println!` → `tracing::info!` with structured fields (cache, available, total)
- **deny.toml corrections**: Fixed 3 stale comments claiming `ring` absent from lockfile;
  updated to accurately describe conditional transitive presence via quinn-proto/rustls-webpki;
  removed misleading "ring" from OpenSSL alternative suggestion
- **JH-2 audit**: Confirmed all 3 envelope dimensions (`mem_mb`, `cpu_cores`, `max_timeout_ms`)
  enforced in `enforce_envelope`. `shader.dispatch` calls it. Pipeline stages forward
  `CallerContext` to `_with_context` variants. **JH-2: FULLY RESOLVED.**

### Session S237 (May 11, 2026) — Wave 8 Phase A: coral-ember Absorption

Absorbed coralReef's `coral-ember` hardware lifecycle modules into `toadstool-ember`.
Created first production `VfioResourceHandle` implementing `ResourceHandle`. Wired
device handle acquisition into the `compute.dispatch.submit` path. Ember is now the
device lifecycle backbone of the dispatch pipeline.

#### Changes

- **Vendor lifecycle absorption**: Complete `vendor_lifecycle/` module absorbed from
  coralReef `coral-ember` — NVIDIA (Kepler, Volta+, Open, Oracle), AMD (Vega 20, RDNA),
  Intel (Xe/Arc), BrainChip (Akida), Generic fallback. `VendorLifecycle` trait with
  `prepare_for_unbind`, `rebind_strategy`, `settle_secs`, `stabilize_after_bind`,
  `verify_health`, `skip_sysfs_unbind`, `available_reset_methods`. 41 vendor lifecycle
  tests pass
- **Observation types**: `SwapObservation`, `SwapTiming`, `HealthResult`,
  `ResetObservation`, `epoch_ms()` — structured observations from driver swaps and resets
- **Ring metadata**: `RingMeta`, `MailboxMeta`, `RingMetaEntry` — GPU ring/mailbox state
  for reconstruction after daemon restart
- **Error types**: `SwapError`, `SysfsError` with full error taxonomy for swap orchestration
- **Sysfs abstraction**: `sysfs` module with `SysfsPort` trait for injectable test doubles,
  `pci_device_path()`, `pin_power()`, `pin_bridge_power()`, `read_pci_id()`,
  `read_power_state()` — replaces `coral-driver::linux_paths` dependency
- **VfioResourceHandle**: First production `ResourceHandle` implementation — wraps BDF +
  optional VFIO fd + `RingMeta`, implements acquire/release/reacquire lifecycle with
  power state validation
- **Dispatch wiring**: `DispatchHandler.device_pool` tracks `HeldResource<VfioResourceHandle>`
  per BDF; `acquire_device_handle()` called pre-dispatch; `compute.dispatch.capabilities`
  reports `ember.held_devices` and `ember.phase`
- **Server dependency**: `toadstool-server` now depends on `toadstool-ember`
- **Tests**: 90 ember tests (48 new: vendor lifecycle 41, observation 6, ring_meta 2,
  sysfs 3, vfio_handle 7) + 4 new trio contract tests (device handle acquisition, reuse,
  per-BDF separation, capabilities ember info). 76 dispatch tests total. All workspace
  tests pass, clippy clean

### Session S236 (May 11, 2026) — Deep Debt: Magic Numbers + Match Safety + Test Refactor

Extracted magic numbers in discovery/config defaults to named constants.
Eliminated `unreachable!()` in `nvpmu/dma.rs` via exhaustive match with early
return. Smart-refactored `dispatch/tests.rs` (1020 LOC) into `tests/` directory
with 4 responsibility-scoped submodules.

#### Changes

- **Magic numbers**: `DiscoveryDefaults` (5 constants), `DiscoveryConfig` (3 constants),
  `EcosystemDiscoverer::DEFAULT_TIMEOUT_SECS` — raw numeric literals replaced with named
  constants for all discovery timeouts, intervals, retry counts, and limits
- **Match safety**: `nvpmu/dma.rs` `allocate_huge()` — replaced two-pass match (guard +
  value with `unreachable!()`) with single exhaustive match where `Standard` returns early
- **Test refactor**: `dispatch/tests.rs` split into `tests/mod.rs` + 4 submodules:
  `core_dispatch.rs` (capabilities, submit, status, result, forward, crypto),
  `shader.rs` (binary formats, compile_result, readback, job tracking),
  `envelope.rs` (JH-2 resource envelope enforcement),
  `trio_contract.rs` (Wave 8 IPC contract: binary_b64, dispatch_dims, shader_info, timing)
- 72 dispatch tests pass, clippy clean workspace-wide

### Session S235 (May 11, 2026) — Wave 8 Compute Trio Foundation

BrainChip vendor ID corrected. Trio-standard IPC contract for `compute.dispatch.submit`.
Gate 2 hardware capabilities for `dispatch_capabilities`. Absorption roadmap documented.

#### Changes

- **Vendor ID fix**: `BRAINCHIP` constant corrected from `0x1e96` to `0x1E7C` (canonical)
  in `pci_discovery.rs` and `hw_learn/helpers.rs`
- **IPC contract**: `compute.dispatch.submit` accepts `binary_b64` (base64, preferred),
  `shader_info`, `dispatch_dims`, buffer `data_b64`; responses include
  `timing { dispatch_ms, readback_ms }`
- **Gate 2 capabilities**: `dispatch_capabilities` returns `gpu_count`, `architectures`
  (deduplicated list e.g. `["sm75", "rdna3"]`), `vfio_status { available, device_count }`,
  per-GPU `architecture` field
- **`gpu_architecture()` helper**: Maps (vendor, device_id) to compute architecture strings
- **Absorption roadmap**: Phases A-D (ember, glowplug, cylinder, local dispatch) documented
  in NEXT_STEPS.md
- +9 trio contract tests, +1 updated capabilities test

### Session S234 (May 11, 2026) — IPC Env Var Expansion Contract

Documented JSON-RPC methods as "pre-resolved only" — `${VAR}`/`$VAR` expansion
is CLI-only (`load_workload_file`). IPC callers must send fully resolved values.

#### Changes

- **Contract documentation**: METHODS.md updated with trio-standard IPC contract details
- **`compute.execute`**: Added missing method to METHODS.md (was undocumented)
- **Code-level docs**: `submit_workload` and `dispatch_submit_with_context` annotated
  with pre-resolved value contract
- **README**: IPC contract section added

### Session S219 (May 3, 2026) — Deep Debt: Production Stubs + Lock Safety + Coverage Expansion

Comprehensive deep debt sweep addressing all remaining production stubs, lock panics,
hardcoding, and thin test coverage in foundational crates.

#### Production stub evolution (3 stubs → typed errors)

- **`CoordinationConnection::test_endpoint_health`** — gRPC TCP and MessageQueue non-Unix
  health checks evolved from silent `Ok(())` to `ToadStoolError::not_supported` with
  migration guidance. Only Unix socket probing returns success.
- **`LegacyCompatibilityLayer::execute_with_compatibility`** — evolved from returning
  `Ok(ExecutionResponse::default())` (silent fake success) to `Err(not_supported)` with
  guidance to use capability-based execution dispatch.
- **Monitoring `reporting.rs`** — 2 `Mutex::lock().expect("poisoned")` calls evolved to
  `map_err(|e| ResourceMonitorError::LockPoisoned(...))` with new error variant.

#### Hardcoding evolution

- **`/tmp/biomeos-runtime` fallback** — made configurable via `BIOMEOS_RUNTIME_DIR` env
  var. Resolution order: `XDG_RUNTIME_DIR` → `/run/user/{uid}` → `BIOMEOS_RUNTIME_DIR` →
  `/tmp/biomeos-runtime` (last resort).

#### Test coverage expansion (+98 tests)

- **`toadstool-ember`** (26 new tests): `HeldResource` lifecycle (10), `LendState`/
  `LendReceipt` (5), `MetadataStore` edge cases (6), `SwapJournal` serde + filtering (5)
- **`toadstool-glowplug`** (45 new tests): `DeviceId` all variants (7), `DeviceSlot`
  state machine (9), `HealthStatus` usability + serde (8), `Unbound` personality (7),
  `NoFirmwareInterface` null object (6), `SwapOrchestrator`/`SwapObservation` (8)
- **22,538 tests**, 0 failures, clippy clean, fmt clean

### Session S218 (May 3, 2026) — BTSP Phase 3 Transport Switch Verification

Closes primalSpring downstream audit finding: "Phase 3 transport switch verification —
verify that after `btsp.negotiate`, the connection transitions to encrypted frame I/O
for subsequent messages."

**Verification result**: Transport switch logic confirmed correct. After `btsp.negotiate`
returns `Negotiated(keys)`, both server (`unix.rs`) and daemon (`jsonrpc_server.rs`)
exclusively use `read_encrypted_frame`/`write_encrypted_frame` for all subsequent I/O.
The negotiate JSON-RPC response is the last NDJSON message; no NDJSON fallback exists
inside the encrypted loop. No interop gap in the code path.

#### New tests (15 total)

- `framing::encrypted_frame_round_trip` — server→client encrypted frame write+read
- `framing::encrypted_frame_directional_keys` — bidirectional encrypted request/response
- `framing::encrypted_frame_wrong_keys_rejects` — wrong keys yield `InvalidData`
- `framing::encrypted_frame_multiple_round_trips` — sequential encrypted frames
- `json_line::negotiate_chacha20_returns_negotiated_with_keys` — negotiate success path
- `json_line::negotiate_null_cipher_when_unsupported` — AES-256-GCM falls back to null
- `json_line::negotiate_not_negotiate_for_other_methods` — non-negotiate lines pass through
- `json_line::negotiate_not_negotiate_for_empty_line` — empty lines pass through
- `json_line::negotiate_null_cipher_when_no_client_nonce` — missing nonce → null fallback
- `json_line::negotiate_preferred_cipher_hyphen_variant` — `chacha20-poly1305` accepted
- `json_line::negotiate_preferred_cipher_underscore_variant` — `chacha20_poly1305` accepted
- `json_line::negotiate_then_encrypted_frame_exchange` — **full E2E**: negotiate → derive
  client keys from response → encrypted request → server decrypt → encrypted response →
  client decrypt. Verifies key symmetry, wire format, and complete transport switch.

#### Other changes

- `NegotiateOutcome` — manual `Debug` impl (redacts keys, avoids leaking secret material)
- `try_handle_negotiate` doc comment — documented BufReader pipelining hazard
- `primal_sockets::discovery` — wrapped 3 `capability_to_biomeos_fallback` tests in
  `temp_env::with_vars` to fix env-var race condition (same pattern as S217 fix)
- 22,440+ tests, 0 failures, clippy clean, fmt clean

### Session S217 (May 2, 2026) — Deep Debt: Flaky Test Fix + Orphan Module Recovery + Coverage Expansion

- FIXED: Flaky `primal_sockets::get_socket_path_for_capability_*` tests — wrapped convenience API tests in `temp_env::with_vars` to isolate from `DISCOVERY_SOCKET` / `BIOMEOS_*_SOCKET` env pollution during parallel workspace runs
- RECOVERED: 6 orphaned modules in `integration-primals` wired into module tree — `error.rs` (PrimalError types), `client.rs` (Unix JSON-RPC client), `orchestrator.rs` (biome deployment), `services.rs` (ServiceManager), `manifest/` (rich BiomeManifest), `types/` (PrimalRegistry)
- ADDED: 35+ new inline tests across 5 previously-untested modules:
  - `orchestrator.rs`: manifest validation, endpoint config, deploy error paths, register/get primal (7 tests)
  - `types/registration.rs`: registry CRUD, serde roundtrips, overwrite semantics (7 tests)
  - `client.rs`: constructor, serde roundtrips, error classification on missing sockets (5 tests)
  - `cloud_provider_trait/registry.rs`: provider registration, lookup, listing (5 tests)
  - `substrate_detection/probe.rs`: command existence, distro detection, package probing (4 tests)
- FIXED: `client.rs` type error (`AsRef<Path>` → `Into<PathBuf>` for `UnixJsonRpcClient::new`)
- FIXED: `manifest/config.rs` missing `HealthCheckConfig` re-export from `config_bases`
- CLEANED: Removed unused `PrimalResult` import from `types/primal.rs`
- 22,429+ tests, 0 failures, clippy clean, fmt clean

### Session S216 (May 2, 2026) — Deep Debt: Production Stub Evolution + Dependency Hygiene + Lock Safety

- EVOLVED: Message queue coordination transport from fabricated `Success` response to proper `NotSupported` error — no more synthetic success in production code
- EVOLVED: `ResourceOrchestrator` all 12 `.expect("lock poisoned")` calls to `Result<_, OrchestrationError::LockPoisoned>` — `register_tenant`, `release`, `tenant_usage`, `all_usage`, `device_count` now return `Result`
- REMOVED: Dead `DEFAULT_ESTIMATED_COMPLETION_SECS` constant (was only used by removed MQ stub)
- FIXED: Advisory `RUSTSEC` for `tar 0.4.44` — updated to `0.4.45`
- FIXED: Yanked `drm 0.14.2` — downgraded to `0.14.1` (non-yanked)
- CLEANED: `deny.toml` stale skip entries (naga, wgpu) — both resolved to single versions
- VERIFIED: `ring` not in dependency tree (no C FFI crypto in graph)
- VERIFIED: `cargo deny check` — all four gates (advisories, bans, licenses, sources) pass clean
- VERIFIED: All `Box<dyn Trait>` usages are open-by-design traits (runtime registration) — enum dispatch not appropriate
- VERIFIED: All unsafe code (49 blocks) is legitimate hardware containment with SAFETY docs
- VERIFIED: All hardcoded paths are env-configurable or legitimate kernel-standard paths
- VERIFIED: No production files >800 LOC
- 22,429+ tests, clippy clean, fmt clean, zero warnings

### Session S215 (May 2, 2026) — BTSP Phase 3: Encrypted Channel (ChaCha20-Poly1305)

- ADDED: `btsp/phase3.rs` — `Phase3SessionKeys` with HKDF-SHA256 key derivation, ChaCha20-Poly1305 encrypt/decrypt, `NegotiateParams`/`NegotiateResponse` types
- ADDED: `btsp.negotiate` JSON-RPC handler in `json_line.rs` — `try_handle_negotiate()` parses negotiate request, derives session keys, returns cipher + server_nonce
- ADDED: `NegotiateOutcome` enum for clean plaintext→encrypted transition signaling
- ADDED: Encrypted frame read/write in `framing.rs` — `read_encrypted_frame()` / `write_encrypted_frame()` wrapping length-prefixed AEAD frames
- ADDED: `handle_post_handshake_session()` in server Unix handler — intercepts first post-handshake line for Phase 3 upgrade
- ADDED: `handle_encrypted_session()` — server loop over encrypted length-prefixed frames
- ADDED: `daemon_encrypted_loop()` in daemon JSON-RPC server — Phase 3 encrypted session for daemon mode
- ADDED: 7 unit tests for Phase 3 (key derivation roundtrip, encrypt/decrypt roundtrip, tamper detection, short input rejection, deterministic handshake key, nonce non-zero)
- EVOLVED: Server + daemon BTSP paths from hardcoded NDJSON-after-handshake to negotiate-aware (encrypted or null cipher fallback)
- Wire format: `[4B len BE u32][12B AEAD nonce][ciphertext + 16B Poly1305 tag]`
- Key derivation: `HKDF-SHA256(ikm=handshake_key, salt=client_nonce||server_nonce, info="btsp-session-v1-c2s"/"btsp-session-v1-s2c")`
- Compatible with primalSpring Phase 3 client (`negotiate_phase3()`) — null cipher graceful fallback preserved
- 22,429 tests, 0 failures, clippy clean, fmt clean

### Session S214 (May 1, 2026) — PG-46 Fix: BTSP Connection Reuse + Phase 3 Assessment + Debris Cleanup

- FIXED: PG-46 slow initial socket response — `ConnectedJsonRpcClient` reuses single BearDog UDS connection for both `btsp.session.create` and `btsp.session.verify` RPCs (was opening 2 separate connections per handshake)
- EVOLVED: `BTSP_RPC_TIMEOUT` from 3s to 2s — both RPCs now fit within 5s handshake budget (was 3+3=6s > 5s envelope race)
- ADDED: `ConnectedJsonRpcClient` type in `unix_jsonrpc_client.rs` — persistent UDS connection for sequential RPC calls per `SOURDOUGH_BTSP_RELAY_PATTERN.md`
- ADDED: Timing instrumentation in BTSP JSON-line relay (`Instant`-based tracing for connect, create, verify, total)
- ADDED: `TOADSTOOL_SOCKET_MODE` env var for configurable Unix socket permissions (default 0600)
- REMOVED: Orphan bench files (`crates/testing/benches/hot_paths.rs`, `crates/runtime/secure_enclave/benches/performance.rs`) — no `[[bench]]` targets
- REMOVED: Unused `rmp-serde` workspace dependency
- FIXED: Stale WebSocket references in server and client crate doc headers
- FIXED: `examples/Cargo.toml` `temp-env` pinned version → `{ workspace = true }`
- ASSESSED: BTSP Phase 3 readiness — ECDH X25519 implemented; cipher negotiation partial (no AES-GCM); stream wrapping not yet implemented
- 22,423 tests, 0 failures, clippy clean, fmt clean

### Session S213 (Apr 30, 2026) — Deep Debt: Lint Reason Sweep + Capability-Based Names + Orchestrator Resilience

- EVOLVED: All remaining bare `#[allow]`/`#[expect]` attrs given `reason = "..."` across 12 files (network config, service mesh, mdns, monitoring collection, validation, ecosystem discovery/types, interned strings, tarpc client, server config)
- EVOLVED: GPU backend stubs from hardcoded primal names (`barraCuda`/`coralReef`) to capability-based discovery language (`gpu.dispatch.cuda` capability URIs) in cuda_impl/mod.rs and backends/mod.rs
- EVOLVED: `WorkloadOrchestrator` lock handling from `expect("lock poisoned")` panics to `Result<_, OrchestrationError::LockPoisoned>` returns — `register_substrate`, `num_substrates`, `stats` now return `Result`
- ADDED: `OrchestrationError::LockPoisoned` variant
- 0 failures, clippy clean, fmt clean

### Session S212 (Apr 30, 2026) — Coverage Push: primalSpring Phase 56c Audit Response

- ADDED: ~100 new inline `#[cfg(test)]` tests across 10 previously-untested production files
- COVERED: server identity/capability/discovery handlers (8 tests)
- COVERED: server job handler error paths, gate routing, list/cancel (16 tests)
- COVERED: CLI metrics collectors + dispatch enum (15 tests)
- COVERED: monitoring platform Linux proc parsers + live-process metrics (8 tests)
- COVERED: auto_config platform detection (Linux/macOS/Windows/unknown + HW scaling, 12 tests)
- COVERED: auto_config config generation (small/large HW, security, history cap, 8 tests)
- COVERED: auto_config NL templates + fallback chains (8 tests)
- COVERED: auto_config config builder (chaining, defaults, full build, 4 tests)
- COVERED: distributed security_provider dispatch via mock (full lifecycle, 7 tests)
- COVERED: distributed crypto_dispatch (provider identity + capabilities, 2 tests)
- FIXED: Rust 2024 keyword collision (`gen` → `cg` in generation.rs tests)
- 1,004 new test lines across 10 files. 0 failures, clippy clean, fmt clean

### Session S211 (Apr 30, 2026) — Deep Debt: Lint Reason + Dep Unification + Feature Cleanup + hw-safe Expect→Result

- EVOLVED: All remaining production `#[expect]` attrs to include `reason = "..."` (~30 sites across 25 files)
- UNIFIED: `tokio`, `serde`, `uuid` in `runtime/edge` and `tokio` dev-dep in `akida-driver` to `{ workspace = true }`
- REMOVED: Stale feature flags `pure-rust` (cli), `industrial`, `embedded-hw` (specialty)
- EVOLVED: hw-safe `expect()` → `Result`: `HugePageMemory` and `DeviceMmap` null-pointer post-mmap checks now return `NullPointer` error
- 7,842 lib-only tests, 0 failures, clippy clean, fmt clean

### Session S210 (Apr 29, 2026) — PG-46: BTSP Handshake Timeout

- ADDED: Bounded timeouts to JSON-line BTSP handshake relay (5s total, 3s per-RPC)
- ADDED: `UnixJsonRpcClient::call_with_timeout`
- ADDED: `BtspJsonLineError::Timeout` variant for clear error reporting
- Resolves PG-46 (short-timeout reads returning empty responses)
- 7,842 lib-only tests, 0 failures

### Session S209 (Apr 29, 2026) — Deep Debt: Lint Reason + Dep Unification + Auth Capability

- EVOLVED: All crate-level `#![allow]` attrs to include `reason =` (7 embedded/neuromorphic/native/testing crates)
- EVOLVED: ~30 production `#[expect(deprecated)]`/`#[allow(deprecated)]` attrs with `reason =`
- UNIFIED: `sha2`, `serde_json`, `tracing`, `thiserror`, `tracing-subscriber`, `tokio-test` to `{ workspace = true }` in 23 Cargo.toml files
- EVOLVED: Auth backend hardcoded `well_known::BEARDOG` issuer → capability-based `capabilities::CRYPTO`
- 7,842 lib-only tests, 0 failures, clippy clean, fmt clean

### Session S208 (Apr 28, 2026) — Deep Debt: Unsafe Allow + Feature Hygiene + Expect→Result

- REMOVED: Unnecessary `#[allow(unsafe_code)]` from `glowplug/mod.rs` (no unsafe code in module)
- REMOVED: 4 empty no-op feature flags from CLI crate (`ecosystem`/`universal`/`monitoring`/`templates`)
- EVOLVED: `InputManager::subscribe_events` from panic to `Result`
- EVOLVED: `ProtocolEngine::build_*` methods from `.expect()` to `Option::insert`
- EXTRACTED: Edge discovery port literals to `well_known_ports` module constants
- 7,842 lib-only tests, 0 failures, clippy clean, fmt clean

### Session S207 (Apr 28, 2026) — Self-Registration via DISCOVERY_SOCKET

- EVOLVED: `register_with_coordination()` → `register_with_discovery()` — sends `ipc.register` to Songbird via `DISCOVERY_SOCKET`
- ADDED: `find_by_capability` uses `ipc.find_capability` via discovery path
- DEPRECATED: `register_with_coordination()` with migration path
- 7,842 lib tests, 0 failures

### Session S206 (Apr 28, 2026) — Lint Evolution + Dep Hygiene + Feature Cleanup

- EVOLVED: All ~40 bare `#[allow(...)]` in production to `#[allow(..., reason = "...")]`
- UNIFIED: `humantime-serde`, `rand`, `tokio-util`, `temp-env` to `{ workspace = true }` in 20+ Cargo.toml files
- REMOVED: GPU `spirv`/`jit`/`testing` features + deps; testing `integration-tests`/`benchmarks`/`wiremock`
- EVOLVED: `test-mocks` removed from `toadstool` core default features
- 7,841 lib tests, 0 failures, clippy and fmt clean

### Session S205 (Apr 28, 2026) — Phase 55: Encrypted Compute Dispatch + Discovery Socket

- ADDED: Compute payloads encrypted via Tower `crypto.encrypt` before dispatch, decrypted on result return
- ADDED: `DISCOVERY_SOCKET` env var as highest-precedence tier for capability resolution
- ADDED: `retrieve_purpose_key()` to `SecurityClient` for BearDog `secrets.retrieve`
- 7,841 lib tests, 0 failures, clippy and fmt clean

### Session S204 (Apr 26, 2026) — Deep Debt Evolution: Safety Docs, Constants, Dep Hygiene, Mock Isolation, Lint Reason, Deny Cleanup

#### Phase 1: Unsafe Safety Documentation
- ADDED: `// SAFETY:` comments to all 13 unsafe blocks in `plugin_system/ffi_loader.rs` — the last file in the codebase without them. All 49 unsafe blocks across 16 files now have SAFETY documentation.

#### Phase 2: Hardcoded → Capability-Based
- EVOLVED: `instance_id()` in `universal/provider.rs` — `"toadstool-main"` → `INSTANCE_ID` constant (derived from `PRIMAL_NAME`)
- EVOLVED: `display.get_capabilities` primal_id in `display/ipc/dispatch.rs` — `"toadstool-primary"` → `PRIMAL_NAME` constant
- EVOLVED: mDNS browse in `discovery_engine/mod.rs` — duplicate `"_toadstool._tcp.local."` string → `TOADSTOOL_SERVICE_TYPE` constant

#### Phase 3: Dependency Hygiene
- UNIFIED: `serde_yaml_ng` to `{ workspace = true }` in 5 crates (cli, integration/primals, testing, management/performance, security/policies)
- REMOVED: unused `humantime-serde` from CLI Cargo.toml (no imports found)
- ALIGNED: `rustix` 1.0 → 1.1 in secure_enclave (matches workspace)
- FIXED: stale WASM/zstd comment in CLI Cargo.toml — `toadstool-runtime-wasm` uses wasmi (pure Rust)

#### Phase 4: Mock Isolation
- GATED: `InMemoryAgentBackend`, `AgentBackendDispatch::InMemory`, `AgentDeploymentManager::with_inmemory` behind `#[cfg(any(test, feature = "test-mocks"))]` — matches existing pattern for auth/storage

#### Phase 5: Lint Evolution
- EVOLVED: bare `#[allow(...)]` → `#[allow(..., reason = "...")]` in 9 crate lib.rs files + 1 struct (`resource_metrics.rs`)

#### Phase 6: deny.toml Cleanup
- REMOVED: stale `BSD-3-Clause-Clear` license allow (no tfhe/FHE crates in tree)
- ACTIVATED: `zstd-sys` ban (was commented out)
- DOCUMENTED: `ring` clarify entry as defensive-only (ring banned and absent from lockfile)

#### Metrics
- 7,832 lib tests, 0 failures, clippy clean, fmt clean
- 30 files changed, 133 insertions, 50 deletions

### Session S203i (Apr 14, 2026) — Deep Debt: Massive Test Extraction + Hardcoding Evolution

#### Smart File Refactoring (52 production files — test extraction)
- EXTRACTED: inline `#[cfg(test)] mod tests { ... }` blocks from 52 production files into companion `*_tests.rs` files
- Pattern: `#[cfg(test)] #[path = "{name}_tests.rs"] mod tests;` — consistent with repo convention
- Affected crates: `core/config`, `core/common`, `core/toadstool`, `core/nvpmu`, `core/sysmon`, `toadstool-core`, `server`, `cli`, `auto_config`, `distributed`, `integration/protocols`, `integration/security`, `management/performance`, `runtime/container`, `runtime/orchestration`, `runtime/specialty`, `runtime/display`, `runtime/secure_enclave`, `runtime/gpu`, `security/sandbox`, `neuromorphic/akida-driver`, `ml/burn-inference`
- Total test lines extracted: ~10,000+ lines moved from production files to dedicated test files
- 25 production files remain >500 lines (pure production code — hardware drivers, type definitions, crypto managers — no extractable test blocks)

#### Hardcoding Evolution
- EVOLVED: `FallbackEndpoints::fallback_endpoint()` — replaced literal `"localhost"` with `DEFAULT_HOSTNAME` constant
- EVOLVED: `dispatch_submit` note — removed hardcoded `CORALREEF_URL` reference, replaced with capability-neutral guidance
- EVOLVED: `shader_dispatch` note — removed hardcoded `CORALREEF_URL / CORALREEF_SOCKET` reference, replaced with capability-neutral guidance

### Session S203h (Apr 14, 2026) — benchScale: TCP Idle Timeout (primalSpring exp082)

#### TCP Idle Timeout (benchScale finding)
- ADDED: `TCP_IDLE_TIMEOUT_SECS` constant (300s default) to `core/config/defaults/network.rs`
- ADDED: `tcp_idle_timeout()` helper reads `TOADSTOOL_TCP_IDLE_TIMEOUT_SECS` env override
- EVOLVED: `pure_jsonrpc/connection/tcp.rs` — all read loops (initial, HTTP keep-alive, NDJSON) wrapped with `tokio::time::timeout`. Idle connections now close after 5min (configurable).
- EVOLVED: `tarpc_server/connection.rs` — new `serve_on_tarpc_channel_with_idle_timeout` with per-RPC idle timer reset via `tokio::time::timeout` on stream `.next()`
- EVOLVED: `tarpc_server/mod.rs` — TCP accept loop now uses idle-timeout variant and sets `TCP_NODELAY`
- ADDED: `TCP_NODELAY` set on all accepted TCP streams (JSON-RPC + tarpc)
- ADDED: +2 tests for idle timeout config (default value, env override)
- Resolves primalSpring benchScale exp082 (half-open connection held indefinitely)

### Session S203g (Apr 13, 2026) — Deep Debt: Test Extraction + Deprecated Removal + Idiomatic Evolution

#### Smart File Refactoring (12 production files — test extraction)
- EXTRACTED: `testing/builders.rs` tests → `builders_tests.rs` (680→~513)
- EXTRACTED: `mainframe/as400/mod.rs` tests → `as400_tests.rs` (596→~221)
- EXTRACTED: `backends/cpu/mod.rs` tests → `cpu_tests.rs` (575→~219)
- EXTRACTED: `coordination_integration/client/rpc.rs` tests → `rpc_tests.rs` (575→~247)
- EXTRACTED: `zero_config/service_discovery.rs` tests → `service_discovery_tests.rs` (572→~427)
- EXTRACTED: `security_provider/software_hsm.rs` tests → `software_hsm_tests.rs` (567→~336)
- EXTRACTED: `integration/storage/client.rs` tests → `client_tests.rs` (566→~228)
- EXTRACTED: `ecosystem/adapters/crypto.rs` tests → `crypto_tests.rs` (566→~393)
- EXTRACTED: `security/client_evolved/mod.rs` tests → `client_evolved_tests.rs` (563→~277)
- EXTRACTED: `coordination/distribution.rs` tests → `distribution_tests.rs` (554→~305)
- EXTRACTED: `service_discovery/service.rs` tests → `service_tests.rs` (551→~340)
- EXTRACTED: `toadstool-core/npu_dispatch.rs` tests → `npu_dispatch_tests.rs` (549→~305)

#### Deprecated Code Removal (P1 — zero external callers)
- REMOVED: `FallbackEndpoints::localhost_endpoint` (since 0.3.0) — use `fallback_endpoint`
- REMOVED: `METRICS_PORT` constant (since 0.1.0) — use `toadstool_config::ports::metrics_port()`
- REMOVED: `capability_typical_provider` + entire `primal_capabilities` module (since 0.92.0) — use `infant_discovery`
- REMOVED: `get_primal_default_port` wrappers (since 0.15.0) — use `resolve_capability_port`
- REMOVED: `resolve_legacy_primal_default_port` (zero callers after wrapper removal)
- REMOVED: `TarpcClient::address()` (since 0.2.0) — use `endpoint()`

#### Idiomatic Rust Evolution
- EVOLVED: `discover_gpus_via_wgpu` — replaced blocking `thread::sleep` poll loop with `tokio::sync::oneshot` + `tokio::time::timeout` (async-native, no executor blocking)
- EVOLVED: `dispatch_forward` — replaced full JSON object clone with empty Map fallback when `params` key absent

### Session S203e (Apr 12, 2026) — Deep Debt: Network Centralization + File Refactoring

#### Hardcoded Network Centralization
- CENTRALIZED: 8 network constants to `core/config/defaults/network.rs`
  - `DEFAULT_NETWORK_SUBNET`, `GATEWAY_FALLBACK_IP`, `INTERNAL_IP_BASE`, `INTERNAL_IP_OFFSET`
  - `RFC1918_SCAN_RANGES`, `PROBE_DEFAULT_PORT`, `COMMON_SCAN_SUFFIXES`
  - `TEST_NET_3_PREFIX` / `DOCUMENTATION_PREFIX` (RFC 5737)
- UPDATED: `auto_config/ecosystem_network.rs` — scan ranges/suffixes from constants
- UPDATED: `byob/config.rs` — subnet from constant
- UPDATED: `byob/network_manager.rs` — gateway, IP base, TEST-NET from constants

#### Smart File Refactoring (5 production files)
- EXTRACTED: `byob/byob_types.rs` tests → `byob_types_tests.rs` (585→~280)
- EXTRACTED: `cross_spring_provenance.rs` tests → `cross_spring_provenance_tests.rs` (581→~420)
- EXTRACTED: `gpu_job_queue.rs` tests → `gpu_job_queue_tests.rs` (581→~430)
- EXTRACTED: `handler/silicon.rs` tests → `silicon_tests.rs` (575→~390)
- EXTRACTED: `primal_capabilities/registry.rs` tests → `registry_tests.rs` (581→~375)

#### Deep Audit Results
- Zero TODO/FIXME/HACK/dbg!/Box<dyn Error>/.unwrap()/std::env::set_var in production
- All unsafe in hw-safe/VFIO/DRM/V4L2/GPU containment zones with SAFETY docs
- All mocks properly #[cfg(test)] or feature-gated
- All hardcoded values now centralized to config/defaults constants
