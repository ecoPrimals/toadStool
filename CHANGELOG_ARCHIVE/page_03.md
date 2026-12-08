- All external C deps behind optional features (blake3 pure-Rust confirmed)

### Session S203d (Apr 12, 2026) — LD-04 Resolution: BTSP Auto-Detect + Env-Safe Tests

#### BTSP Plain-Text Auto-Detect (LD-04 Completion)
- RESOLVED: `handle_btsp_connection` now auto-detects protocol via first-byte inspection
  - Binary (first byte < 0x09): proceeds with BTSP handshake + length-prefixed frames
  - Text (first byte >= 0x09): graceful fallback to NDJSON/HTTP JSON-RPC handling
- primalSpring `CompositionContext` can now reach compute capabilities on BTSP-enabled sockets
- `PrependByte<S>` adapter wraps consumed byte back into stream for BTSP path
- Both `#[cfg(feature = "btsp")]` and `#[cfg(not(feature = "btsp"))]` paths updated
- +7 tests: 3 BTSP auto-detect (NDJSON, HTTP, EOF), 4 `is_plaintext_protocol_byte` checks

#### Env-Dependent Test Hardening
- `test_connect_refused` (ipc/platform/tcp.rs): replaced hardcoded port 19999 with ephemeral bind-then-drop
- `verify_service_localhost_unbound_returns_false` (discovery_coverage_tests.rs): same ephemeral pattern

### Session S203c (Apr 12, 2026) — Deep Debt: Smart File Refactoring + Stub Deprecation

#### Smart File Refactoring (10 production files >500 LOC)
- EXTRACTED: `cli/daemon/jsonrpc_server.rs` tests → `jsonrpc_server_tests.rs` (638→391)
- EXTRACTED: `runtime/edge/lib.rs` tests → `lib_tests.rs` (636→404)
- EXTRACTED: `security/policies/types.rs` tests → `types_tests.rs` (604→407)
- EXTRACTED: `runtime/gpu/cpu_resource.rs` tests → `cpu_resource_tests.rs` (596→511)
- EXTRACTED: `nvpmu/power_manager.rs` tests → `power_manager_tests.rs` (595→483)
- EXTRACTED: `management/performance/implementation/mod.rs` tests → `mod_tests.rs` (594→194)
- EXTRACTED: `runtime/gpu/distributed/mod.rs` tests → `mod_tests.rs` (590→417)
- EXTRACTED: `server/handler/transport.rs` tests → `transport_tests.rs` (588→308)
- EXTRACTED: `distributed/cloud/scheduling.rs` tests → `scheduling_tests.rs` (588→409)
- EXTRACTED: `client/lib.rs` tests → `lib_tests.rs` (586→140)

#### Deprecated Stub Cleanup
- DEPRECATED: 4 OpenCL detection stubs in `distributed/universal/detection/gpu.rs`
- REMOVED: Associated OpenCL stub tests (no deprecated API exercising in CI)

#### Deep Audit Results
- All `unsafe` code confirmed in hw-safe/VFIO/DRM containment zones with SAFETY docs
- All mocks properly `#[cfg(test)]` or `#[cfg(any(test, feature = "test-mocks"))]` gated
- All hardcoded values centralized in `core/config/defaults` — zero scattered literals
- `blake3` confirmed pure-Rust (`default-features = false, features = ["std", "pure"]`)
- Zero `Box<dyn Error>`, `.unwrap()`, or `std::env::set_var` in production code

#### Quality Gates
- `cargo clippy --workspace --all-targets`: PASS (0 warnings)
- `cargo doc --workspace --no-deps`: PASS (0 warnings)
- `cargo test --workspace`: PASS (0 failures)

### Session S203b (Apr 12, 2026) — primalSpring LD-04/LD-05: Persistent Connections + Socket Separation

#### LD-04: UDS/TCP Persistent Connection (Blocking)
- EVOLVED: HTTP mode from single-shot (`Connection: close`, return) to HTTP/1.1 keep-alive loop
- EVOLVED: NDJSON mode — empty lines between requests now skipped (previously broke connection)
- FIXED: Multi-step dispatch sequences (submit → status → result) no longer get broken pipe
- ADDED: `handle_http_keepalive_unix` / `handle_http_keepalive_tcp` — keep-alive loop respecting `Connection` header
- ADDED: `handle_ndjson_unix` / `handle_ndjson_tcp` — extracted persistent NDJSON handlers
- Files: `connection/unix.rs`, `connection/tcp.rs`

#### LD-05: Socket Namespace Separation
- FIXED: JSON-RPC and tarpc no longer bind the same `compute.sock` (race condition: tarpc overwrote JSON-RPC socket)
- SEPARATED: JSON-RPC primary → `compute.sock`, tarpc secondary → `compute-tarpc.sock`
- ADDED: `tarpc_socket_filename_for_family()` in `unibin/format.rs` for family-scoped tarpc socket names
- UPDATED: Shutdown cleanup handles both socket files
- Files: `unibin/mod.rs`, `unibin/format.rs`

#### Tests
- ADDED: `test_tcp_http_keepalive_multi_request` — two HTTP requests on one TCP connection
- ADDED: `test_unix_http_keepalive_multi_request` — two HTTP requests on one UDS connection
- ADDED: `test_ndjson_with_blank_lines_between_requests` — blank lines between NDJSON requests
- ADDED: `test_ndjson_unix_persistent_multi_request` — three NDJSON requests on one UDS connection
- ADDED: `tarpc_socket_filename_for_family_*` — 3 socket naming tests

#### Quality Gates
- `cargo fmt`: PASS
- `cargo clippy --workspace --all-targets`: PASS (0 warnings)
- `cargo doc --workspace --no-deps`: PASS (0 warnings)
- `cargo test --workspace`: PASS (0 failures)

### Session S203 (Apr 12, 2026) — Composition Elevation Sprint + Deep Debt Execution

#### Dispatch Wire Contract Standardization (Blocking Composition)
- STANDARDIZED: All 8 `compute.dispatch.*` handlers share canonical envelope: `{domain, operation, job_id, status, output, error, metadata}`
- EVOLVED: `shader.dispatch` domain `"shader.dispatch"` → `"compute.dispatch"` with `operation: "shader"`
- EVOLVED: Pipeline domain `"compute.dispatch.pipeline"` → `"compute.dispatch"` with `operation: "pipeline.submit"` / `"pipeline.status"`
- EVOLVED: Status field from compound strings (`"failed: msg"`) to clean enum values + separate `error` field
- EVOLVED: Inline result/bdf/workgroup fields → structured `output` + `metadata` objects
- ADDED: `DispatchStatus::as_str()` and `PipelineStatus::as_str()` for wire-stable status tags
- ADDED: `specs/DISPATCH_WIRE_CONTRACT.md` — full wire contract documentation for primalSpring typed extractors

#### Smart File Refactoring (4 production files >550 LOC)
- EXTRACTED: `server/background/mod.rs` tests → `tests.rs` (608→72 lines)
- EXTRACTED: `distributed/federation/mod.rs` tests → `tests.rs` (594→109 lines)
- EXTRACTED: `encryption/provider.rs` tests → `provider_tests.rs` (568→257 lines)
- EXTRACTED: `runtime/universal/runtime.rs` tests → `runtime_tests.rs`, `RuntimeStats` → `stats.rs` (576→249 lines)

#### Primal Name Evolution
- DEPRECATED: `get_primal_default_port` with migration path to `resolve_capability_port`
- MIGRATED: All callers to capability identifiers (COORDINATION, SECURITY, STORAGE, PLATFORM)

#### Unsafe Code Evolution
- EVOLVED: GPU buffer `access.rs` — `from_raw_parts` → `NonNull::slice_from_raw_parts` (safe metadata) + scoped `unsafe { .as_ref() }`
- DOCUMENTED: Safety contracts narrowed to aliasing-only invariant

#### Port Centralization
- CENTRALIZED: Discovery fallback ports from 4 scattered modules → `common/constants/discovery_ports.rs`
- ADDED: Re-exports via `config/defaults/ports.rs` as single registry

#### Clippy Suppression Cleanup
- RESOLVED: `unused_self` in `estimator.rs` — converted helpers to associated functions
- RESOLVED: `cast_sign_loss`/`cast_possible_wrap` in `auth/mod.rs` — eliminated `as` casts
- DOCUMENTED: `needless_pass_by_ref_mut` in buffer `access.rs` as soundness requirement

#### deny.toml Advisory Cleanup
- REMOVED: 6 stale RUSTSEC ignores (no longer in dependency graph)
- UPDATED: RUSTSEC-2024-0436 reason (paste via statrs→nalgebra→simba chain)

#### Quality Gates
- `cargo fmt`: PASS
- `cargo clippy --workspace --all-targets`: PASS (0 warnings)
- `cargo doc --workspace --no-deps`: PASS (0 warnings)
- `cargo test --workspace`: PASS (0 failures)

### Session S202 (Apr 11, 2026) — Deep Debt Execution: Capability-Based Evolution

#### Hardcoded Literal Evolution
- EVOLVED: `self_identity.rs` — `"toadstool"` literal → `PRIMAL_NAME` constant (single-sourced)
- EVOLVED: `bear_dog/client.rs` — `"toadstool"` audit service_id → `PRIMAL_NAME`
- EVOLVED: `identity.rs` — JSON-RPC `capabilities.list` type field → `PRIMAL_NAME`
- EVOLVED: `dispatch/capabilities.rs` — `"coral_reef_available"` → `"shader_compiler_available"` (capability-based API key)

#### Primal-Name Doc Comments → Capability Wording
- Evolved ~15 production doc comments across `bear_dog/client.rs`, `auth.rs`, `coordinator/adapter.rs`, `coordinator/mod.rs`, `adapters/mod.rs`, `capabilities/mod.rs`, `services/mod.rs`, `infrastructure_templates.rs`, `primal_sockets/mod.rs`, `primal_identity.rs`, `primal_discovery_mdns.rs`, `doctor/types.rs`, `config_utils/network.rs`, `capability_types.rs`, `executor/workload/runtime.rs`, `services/types.rs`
- Philosophy: "We don't know specific primals. We know capabilities."

#### Dead Code Removal
- REMOVED: `proxy_to_barracuda` legacy alias (dead code, `#[expect(dead_code)]` — no callers)

#### Smart Refactoring
- `jsonrpc_server.rs`: Extracted `dispatch_or_parse_error()` helper — DRY'd 3 duplicated parse-error-response patterns (Unix NDJSON, TCP, BTSP)

#### Dependency Evolution
- `toadstool-runtime-specialty`: `serialport` made optional behind `serial-transport` feature (ecoBin compliance — C/libudev not pulled into default builds)

#### Quality Gates
- `cargo fmt`: PASS
- `cargo clippy -- -D warnings`: PASS (0 warnings)
- `cargo test --workspace`: PASS (0 failures)

### Session S201 (Apr 11, 2026) — primalSpring Gap Closure & Coverage Push

#### primalSpring Downstream Audit Resolution
- CONFIRMED: Pipeline scheduling gap (compute.dispatch.pipeline.submit) fully resolved in S199 — the audit's "REMAINING DEBT" entry was stale relative to its own conclusion
- CONFIRMED: D-RUSTIX-DISPLAY-038 (V4L2 ioctl migration) — genuinely blocked on rustix evolution, properly documented
- CONFIRMED: D-ASYNC-DYN-MARKERS — genuinely blocked on Rust language evolution, ~55 markers properly document constraint
- CONFIRMED: All springs should use stable `compute.dispatch.pipeline.submit` (S199) for multi-stage workloads

#### Coverage Push: +46 New Tests
- **Wire L3 structural tests** (14 tests): cost_estimates/operation_dependencies field validation, tier correctness, GPU-eligible verification, pipeline latency ordering, dependency DAG consistency (all prereqs exist in cost_estimates, no self-references)
- **Dispatch types tests** (12 tests): Display impls for DispatchStatus/PipelineStatus/PipelineSubstrate, serde roundtrip, PipelineStageRequest deserialization (with/without substrate), PipelineStageResult serialization, equality semantics
- **Security hardening — rate_limiter tests** (6 tests): threshold enforcement, client independence, ban rejection, ban isolation, daily limit enforcement
- **Security hardening — intrusion detection tests** (7 tests): auto-ban at threshold, risk score accumulation, ban expiry, manual ban, client isolation
- **Security hardening — input_validator tests** (13 tests): XSS/SQL injection/command injection rejection, case-insensitive matching, max length enforcement, HTML entity sanitization, null byte removal, truncation, empty input, permissive config
- **Security hardening — audit logger tests** (7 tests): event logging/retrieval, limit enforcement, recency ordering, serde roundtrip, severity ordering, event type serialization

#### Quality Gates
- `cargo check`: PASS
- `cargo clippy -D warnings`: PASS (0 warnings)
- All 46 new tests passing

### Session S200 (Apr 11, 2026) — Deep Debt Cleanup & Modernization

#### Service Discovery Refactoring
- REFACTOR: Extracted `localhost_capability_fallback`, `services_from_eco_primals_runtime_sockets`, and `biomeos_category` from `service_discovery/service.rs` → new `fallback.rs` module
- `service.rs` reduced from 755 → 552 lines (logically cohesive: cache-based discovery only)
- `fallback.rs`: 186 lines, cleanly owns all fallback resolution (Unix socket probing, TCP fallback, capability socket paths)

#### `DiscoveredService` Construction Modernization
- NEW: `DiscoveredService::discovered_now()` constructor — eliminates 8+ repetitive `SystemTime::now()` / `healthy: true` / `HashMap::new()` patterns
- NEW: `DiscoveredService::with_metadata()` builder method — fluent API for attaching metadata
- All fallback construction sites updated to use builder API (reduces ~120 lines of boilerplate)

#### Dependency Evolution: rustix 0.38 → 1.1
- EVOLVED: `toadstool-cli` dev-dependency: rustix 0.38 → 1.1 (Signal::Int → Signal::INT, Signal::Term → Signal::TERM)
- DOCUMENTED: `toadstool-display` stays on rustix 0.38 until V4L2 ioctl wrappers migrate from `Getter`/`Updater`/`Setter` API to rustix 1.x `Ioctl` trait pattern
- All workspace crates now on rustix 1.x except `display` (requires ioctl API migration)

#### Deep Debt Audit Results
- **Hardcoding**: All hardcoded IPs/ports/primal names verified — 100% in `#[cfg(test)]` blocks or centralized constants (`defaults/network.rs` uses port 0 everywhere)
- **Mocks**: All `MockProvider`, `MockPrimal`, `InMemoryAuthBackend` verified — 100% under `#[cfg(test)]` or `#[cfg(any(test, feature = "test-mocks"))]`
- **Production .unwrap()**: Zero production unwraps confirmed — all `.unwrap()` in test code only
- **Production .expect()**: 3 justified `#[expect(clippy::expect_used)]` with documented reasons (compile-time constant, catastrophic system failure, assertion-guarded)
- **Unsafe code**: ~66 blocks, all in hardware containment crates (hw-safe, nvpmu, akida-driver, display) with SAFETY comments
- **NOTE(async-dyn)**: ~55 markers identified — these CANNOT be resolved until Rust stabilizes `dyn Trait` with native async fn; markers accurately document the constraint

#### Quality Gates
- `cargo fmt --check`: PASS (0 violations)
- `cargo clippy --workspace --all-targets --all-features`: PASS (0 warnings)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`: PASS
- `cargo test --workspace`: PASS (0 failures)

### Session S199 (Apr 11, 2026) — Pipeline Dispatch (primalSpring Upstream Gaps)

#### Pipeline Dispatch — Ordered Multi-Stage Compute (neuralSpring PG-05)
- NEW: `compute.dispatch.pipeline.submit` JSON-RPC method — accepts a DAG of stages with dependency edges, validates the graph (no cycles, known stages), executes in topological order via Kahn's algorithm
- NEW: `compute.dispatch.pipeline.status` JSON-RPC method — query pipeline execution progress
- Per-stage `previous_results` forwarding: downstream stages receive outputs from completed upstream stages
- Supported stage methods: `compute.dispatch.submit`, `shader.dispatch`
- Pipeline types: `PipelineStageRequest`, `PipelineJob`, `PipelineStatus`, `PipelineSubstrate` (scheduling hint)
- Wire L3 cost estimates for pipeline methods
- Semantic mappings: `compute.pipeline.submit` → `pipeline_submit`, `compute.pipeline.status` → `pipeline_status`
- `compute.dispatch.capabilities` now advertises pipeline methods
- 16 new tests: topological sort (linear, diamond, cycle, unknown stage, no edges), parse_edges, pipeline submit (empty, single, multi-stage ordered, cycle, unsupported method, result forwarding), pipeline status (found, not found)

#### primalSpring Upstream Gap Resolution
- Resolves PG-05 (Medium): stable `compute.dispatch.submit` / `compute.execute` IPC for wetSpring, neuralSpring, airSpring deployment-time hardware routing
- Resolves neuralSpring pipeline scheduling (Low): ML inference needs ordered dispatch (tokenize → attention → FFN) — now supported via DAG pipeline API
- Context: `wateringHole/PORTABILITY_DEBT_AND_NODE_DELEGATION.md` Node Atomic delegation pattern — toadStool owns DRM/VFIO lifecycle, consumers dispatch via IPC

#### Quality Gates
- `cargo fmt --check`: PASS (0 violations)
- `cargo clippy --workspace --all-targets --all-features`: PASS (0 warnings)
- All pipeline files <700 lines (pipeline.rs: 669, types.rs: 148)
- All `#[expect(dead_code)]` annotations with documented reasons

### Session S191 (Apr 8, 2026) — Wire Standard L3 Cost Estimates + Deep Debt Audit

#### Wire Standard L3: Compute Cost Model
- `capabilities.list` now returns `cost_estimates` (55+ methods) and `operation_dependencies` (20+ prerequisite chains)
- Cost model: energy/time/compute intensity — not monetary. Fields: `cpu`, `gpu_eligible`, `latency_ms`, `energy`, `memory_pressure`
- Completes Wire Standard Level 3 (partial) compliance for ToadStool

#### User-Visible Primal Name Cleanup (4 strings, 3 files)
- `cli_root.rs`: "BearDog cryptographic security" → "Cryptographic security"
- `dispatch/manifest.rs`: "BearDog Required" → "Security Required"
- `universal.rs`: 4× "Songbird" → "coordination service" in error messages and doc comments

#### Debris Removal
- Deleted stale root `biome.yaml` (unreferenced, hardcoded primal names, HTTP health checks)

#### Fresh Audit Results (All Clean)
- **0** production TODOs/FIXMEs/HACKs
- **0** user-visible hardcoded primal names
- All 20 files >800L are test files; production all <400L
- All unsafe code in containment crates (hw-safe, nvpmu, display, gpu)
- All mocks properly `#[cfg(test)]` gated
- External C deps: only `esp-idf-sys` (optional IoT) + `core-foundation-sys` (optional macOS)
- **21,514 tests**, 0 failures

### Session S190 (Apr 8, 2026) — Wire Standard L2 Compliance

- `health.liveness` returns `"status": "alive"` (Wire Standard L1)
- `capabilities.list` returns wire envelope: primal, version, methods, provided/consumed capabilities
- `identity.get` returns `domain: "compute"`, `license: "AGPL-3.0-or-later"` (Wire Standard L2)
- Separated `compute.capabilities` (hardware metadata) from `capabilities.list` (wire envelope)

### Session S189 (Apr 7, 2026) — GAP-MATRIX-05 Resolution + Debris

- Server mode docs: comprehensive rewrite of `SERVER_METHODS.md` (67 methods, 11 namespaces) and `DAEMON_MODE_USER_GUIDE.md`
- Deleted stale `examples/biome-production.yaml` (392L, unreferenced)
- Un-ignored `test_only_acceptable_sys_crates`, refined `-sys` filter, added `drm-sys` to acceptable list
- Fixed broken `TESTING.md` link, stale `CHANGELOG.md` TODO claim

### Session S184 (Apr 5, 2026) — Deep Debt Phase 3: Final Async I/O, 5 Refactors, Last String Evolution

#### Async I/O Fix (1 file, 2 functions)
- `cli/commands/doctor/checks.rs`: `check_hardware_health` + `check_ecosystem_health` → `tokio::fs`
- Zero remaining blocking std::fs in async functions across workspace crates

#### Large File Smart Refactoring (5 files)
- `cli/universal/operations/utilities.rs` (619L) → `utilities/{mod,platform_id,platform_metadata,hardware,tests}.rs`
- `cli/executor/commands.rs` (619L) → `commands/{mod,new_run,up_background,down_list,logs,tests}.rs`
- `core/toadstool/semantic_methods.rs` (617L) → `semantic_methods/{mod,mappings_core,mappings_extended,tests}.rs`
- `cli/ecosystem/adapters/coordination.rs` (615L) → `coordination/{mod,types,adapter,tests}.rs`
- `core/toadstool/ecosystem/types.rs` (607L) → `types/{mod,config,connection,messaging,tests}.rs`

#### Final Production String Evolution (~8 strings, 4 files)
- `primal_capabilities/adapters.rs`: last "Songbird" → "coordination service"
- `capability_discovery/mod.rs`: "Songbird" → "coordination service"
- `infant_discovery/sources/service_mesh.rs`: "Songbird" → "coordination service"
- `beardog_integration/client/mod.rs`: "BearDog"/"Beardog" → "security/crypto service"

#### dead_code Attribute Review (4 items)
- All 4 reviewed; all confirmed still dead in lib builds (used only in tests) — allows retained

#### Quality
- 21,853 tests (0 failures), fmt clean, Clippy clean
- Zero blocking std::fs in async (workspace crates)
- Zero primal-name strings in production log/error macros (NestGate/Squirrel already clean)

### Session S183 (Apr 4, 2026) — Deep Debt Evolution: Async I/O, Refactoring, String Evolution Phase 2

#### Async I/O Fix (2 files)
- `server/tarpc_server.rs` `serve_unix`: `std::fs::{create_dir_all,remove_file,metadata,set_permissions}` → `tokio::fs`
- `cli/commands/mode.rs` `execute_mode_command`: `std::fs::{write,read_to_string,remove_file}` → `tokio::fs`

#### Large File Smart Refactoring (5 files)
- `byob/validation.rs` (674L) → `validation/{mod,types,quota,services,tests}.rs`
- `universal/scheduler/execution.rs` (637L) → `execution/{mod,discover,native,wasm,primal,biome_os,tests}.rs`
- `cli/src/lib.rs` (635L) → `lib.rs` (77L) + `error.rs` (94L) + `biome_model.rs` (356L) + `cli_root.rs` (131L)
- `server/pure_jsonrpc/connection.rs` (633L) → `connection/{mod,unix,tcp,tests}.rs`
- `resources/types.rs` (622L) → `types/{mod,requirements,metrics,limits,system,tests}.rs`

#### Production String Evolution Phase 2 (~20 strings, 8 files)
- `primal_capabilities/adapters.rs`: "Songbird" → "coordination service" in 4 tracing macros
- `protocols/transport.rs`: "Songbird" → "coordination service" in error
- `configurator/core/apply_validate.rs`: "Songbird" → "coordination service" in 4 info! messages
- `analytics/implementation/mod.rs`: "Songbird" → "coordination service" in 2 info! messages
- `beardog_integration/client/mod.rs`: "BearDog" → "security/crypto service" in 4 format! messages
- `biomeos_integration/auth_backend.rs`: "BearDog" → "security/crypto service" in 4 format!/info! messages
- `biomeos_integration/storage_backend/nestgate.rs`: "NestGate" → "storage service" in 2 messages
- `cli/commands/dispatch/ecosystem.rs`: "NestGate" → "storage service" in info!

#### Quality
- 21,853 tests (0 failures), fmt clean, Clippy clean

### Session S182 (Apr 4, 2026) — primalSpring Audit Response: fmt, lint migration, UniBin --port

#### T1 Build: cargo fmt --all
- Applied `cargo fmt --all` — 1,898 lines of formatting drift resolved (instant grade improvement)

#### T8 Presentation: #[allow] → #[expect] migration
- Migrated ~390 `#[allow(clippy::*)]` → `#[expect(clippy::*, reason = "...")]` for 11 lint categories
- Removed ~40 stale suppressions where the lint no longer fires (dead attributes cleaned)
- Ratio flipped: **355 allow / 530 expect** (was 746/229 — from 76% allow to 40% allow)

#### T2 UniBin: --port wiring
- Wired `--port` argument in legacy `toadstool-server` binary alias (was always passing `None`)
- Now parses `--port N` from argv and forwards to `run_server_main` for TCP bind

#### Audit findings already resolved
- **Clippy**: Already clean (exit 0) — manual_let_else and deprecated GenericArray were fixed in prior sessions
- **License**: All `AGPL-3.0-only` everywhere — no `-or-later` found
- **PII**: All test fixtures use placeholder data (`@example.com`, RFC 5737 IPs)

#### Quality
- 21,853 tests (0 failures), `cargo fmt --check` clean, `cargo clippy -D warnings` clean

### Session S180 (Apr 4, 2026) — Deep Debt Evolution: Async I/O, Refactoring, String Evolution

#### Async I/O Fix (1 file)
- Replaced blocking `std::fs::read_dir` with `tokio::fs::read_dir` in 2 async platform detectors
  (`detect_neuromorphic_platforms`, `detect_edge_iot_platforms` in `distributed/universal/detection`)

#### Large File Smart Refactoring (5 files)
- `server/cross_gate.rs` (660L) → `cross_gate/{mod,types,dispatcher,router,tests}.rs`
- `common/infant_discovery/capabilities.rs` (658L) → `capabilities/{mod,discovered,discovery_traits,substrate,endpoint,standard_capabilities,tests}.rs`
- `distributed/crypto_lock/validation.rs` (652L) → `validation/{mod,types,validators,tests}.rs`
- `toadstool/runtime/mod.rs` (651L) → `mod.rs` (189L) + `tests.rs` (463L)
- `cli/configurator/core.rs` (643L) → `core/{mod,defaults,apply_validate,tests}.rs`

#### Production Log/Error String Evolution (8 files)
- `"Songbird"` → `"coordination service"` in songbird_integration (transport, connection, capability_discovery)
- `"BearDog"` → `"security/crypto service"` in beardog_integration discovery + integration/beardog
- `"NestGate"` → `"storage service"` in integration/nestgate client
- `"Squirrel"` → `"AI/routing service"` in biomeos agent_backend + CLI executor
- `DistributedError` display: "Coordination service registration failed"

#### Quality
- 21,853 tests (0 failures) — net +229 from new module tests
- `cargo clippy --workspace --all-targets -- -D warnings` clean
- Remaining `SONGBIRD_SOCKET` env var refs in tests updated to `BIOMEOS_COORDINATION_SOCKET`

### Session S177 (Apr 4, 2026) — Capability-Based Evolution + Large File Refactoring

#### env_config Primal Name Evolution (14 files)
- Renamed `NetworkEnvConfig` fields: `songbird_port` → `coordination_port`, `beardog_port` → `security_port`,
  `nestgate_port` → `storage_port`, `squirrel_port` → `ai_processing_port`
- Renamed endpoint methods: `songbird_endpoint()` → `coordination_endpoint()`, etc.
- Added `#[serde(alias = "...")]` for backward-compatible deserialization
- `apply_to_config()` now uses capability-named methods directly
- Updated all callers: auto_config, CLI templates, byob config, config tests

#### Deprecated Socket API Removal (7 files)
- Removed `get_beardog_socket_path`, `get_songbird_socket_path`, `get_nestgate_socket_path`
- Removed `get_socket_path_for_service` (primal-name-based)
- Renamed `get_squirrel_socket_path` → `get_routing_socket_path`
- All callers migrated to `get_socket_path_for_capability()`

#### IPC Helpers Cleanup (5 files)
- Removed `connect_to_primal` and `resolve_primal` (zero production callers)
- Modern API: `find_by_capability()` for capability-based peer discovery

#### Large File Smart Refactoring (5 files)
- `provider_registry/mod.rs` (749L) → `mod.rs` (35L) + `tests.rs` (714L)
- `monitoring/lib.rs` (712L) → `lib.rs` (30L) + `tests.rs` (683L)
- `protocols/client/mod.rs` (675L) → `mod.rs` (20L) + `protocol_client.rs` (304L) + `tests.rs` (361L)
- `display/input/parser.rs` (674L) → `parser/{mod,keyboard,mouse,absolute_sync,tests}.rs`
- `config_bases.rs` (667L) → `config_bases/{mod,timeout,health,resources_validation,endpoint_retry_pool,cache_telemetry,tests}.rs`

#### Quality
- 21,624 tests (0 failures) — net −14 from deprecated API test removal
- `cargo clippy --workspace --all-targets -- -D warnings` clean

### Session S176 (Apr 4, 2026) — Deep Debt Evolution: Modern Idiomatic Rust + Capability-Based Cleanup

#### Deprecated API Removal
- Removed 15 deprecated primal-named functions from `config/network.rs` (`default_songbird_endpoint`,
  `get_songbird_port`, `get_songbird_endpoint` × 5 primals)
- Removed `constants::ports` module (zero callers; was just aliases to `capability_fallback`)
- Removed matching deprecated `ConfigUtils` wrapper methods (`get_songbird_port` etc.)
- Updated all test callers to use `capability_fallback` ports or `get_primal_default_port()`

#### Semantic Method Evolution
- Renamed handler targets from `ollama_*` to `inference_*` in semantic method registry
  (`ollama_list_models` → `inference_list_models`, etc.)
- Deprecated `ollama.*` routing aliases still resolve correctly

#### Large File Smart Refactoring (5 files)
- `capability_discovery.rs` (686L) → directory module: `types.rs`, `tests.rs`
- `multi_workload_compositor.rs` (643L) → directory: `types.rs`, `scheduling.rs`, `merging.rs`, `tests.rs`
- `primal_capabilities.rs` (640L) → directory: `parsing.rs`, `registry.rs`, `tests.rs`
- `mdns_discovery.rs` (635L) → directory: `client.rs`, `parser.rs`, `tests.rs`
- `songbird_integration/integration.rs` (661L) → extracted `messaging.rs`, `transport.rs`, `capacity.rs`

#### Dead Code Resolution (12 items)
- `parse_size_string` → moved to test scope
- `HardwareDetector::system_info` → removed (always `None`)
- `EntropyClient::endpoint` → removed (never read)
- `mdns_to_discovered_service` → moved to test scope
- 8 remaining items evolved from `#[allow(dead_code)]` to `#[allow(dead_code, reason = "...")]`

#### Async I/O Fix
- Replaced blocking `std::fs::metadata`/`set_permissions` with `tokio::fs` in `serve_unix`

#### Stub Model Feature-Gating
- Gated `create_stub_model`/`init_neurobench_stubs` behind `cfg(any(test, feature = "dev-stubs"))`
- Production builds can opt out with `--no-default-features`

#### Quality
- 21,638 tests (0 failures)
- `cargo clippy --workspace --all-targets -- -D warnings` clean

### Session S175 (Apr 3, 2026) — Unsafe Reduction Phase 1+2 + Doc Cleanup

#### Phase 1: V4L2 Ioctl Containment
- Extracted all 9 inline `unsafe { ioctl(...) }` blocks from `v4l2/device.rs` into
  `v4l2/ioctl.rs` containment module with 8 safe wrapper functions
- Created `v4l2/types.rs` for `#[repr(C)]` kernel ABI struct definitions
- `device.rs` is now pure safe Rust (0 unsafe blocks)

#### Phase 2: GPU Backend Collapse
- Removed `unsafe fn` from `VulkanBackend::with_device()` and `OpenClBackend::with_context()`
  (bodies contained no unsafe operations)
- Created `GpuPtr` newtype (`#[repr(transparent)]` wrapper for `*mut u8`) consolidating
  6 `unsafe impl Send/Sync` into 2
- Removed `#![allow(unsafe_code)]` from `vulkan.rs` and `opencl.rs`

#### Phase 2: HugePageMemory RAII
- Created `hw-safe::HugePageMemory` RAII type for mmap_anonymous+MAP_HUGETLB+mlock
- Refactored `nvpmu/dma.rs` to use `DmaMemory` enum (`Locked | HugePage`) instead of
  raw pointer fields; unsafe blocks reduced from ~9 to 2

#### Doc Cleanup
- Root docs (README, NEXT_STEPS, DEBT, DOCUMENTATION) updated with S175 unsafe counts
- Fixed NEXT_STEPS coverage checkbox contradiction
- Fixed showcase/QUICK_START `serve` → `server` CLI command
- Fixed ADR README wrong count and broken links
- Added fossil headers to stale architecture docs (BYOB pattern, security migration)
- wateringHole handoff: `TOADSTOOL_S175_UNSAFE_REDUCTION_PHASE12_HANDOFF_APR03_2026.md`
- Archived S171 handoff (>48 hours)

#### Net: consumer unsafe −80% (56→11); total 59 actual (48 containment + 11 consumer)

### Session S174 (Apr 3, 2026) — Unsafe Audit + Reduction

#### Phase 1: Eliminate duplicate VolatileSlice (−9 unsafe blocks)
- Deleted `akida-driver/backends/volatile_access.rs` (195 lines, 6 unsafe blocks) — full
  duplicate of `hw-safe::VolatileMmio` with identical u32/u64 volatile read/write pattern
- Replaced 4 per-method `VolatileSlice::from_raw_parts()` in `mmio.rs` with single `mmio()`
  helper returning `VolatileMmio<'_>` — matches nvpmu pattern

#### Phase 2: Safe DMA fd helpers (−5 unsafe blocks)
- Added `dma_map_fd(RawFd, &VfioDmaMap)` and `dma_unmap_fd(RawFd, &VfioDmaUnmap)` to
  `hw-safe::vfio_dma` — encapsulates `BorrowedFd::borrow_raw` + DMA ioctl in one call
- Updated `nvpmu/dma.rs` (−3 blocks: allocate, allocate_huge, Drop)
- Updated `akida-driver/vfio/dma.rs` (−2 blocks: new, Drop)

#### Net: −10 unsafe blocks (89→79 grep count; 77 actual, 2 are doc-comment false positives)

### Session S173-3 (Apr 3, 2026) — Deep Debt: Smart Refactoring + Coverage Expansion

#### Phase 1: Smart refactoring (6 production files >650L → submodules)
- `core/toadstool/src/workload/mod.rs` (919L) → `spec.rs`, `workload_type.rs`, `spec_tests.rs`
- `neurobench-runner/src/data.rs` (707L) → `sample`, `npy`, `csv`, `benchmarks`, `dataset`, `tests`
- `runtime/edge/src/platforms/esp32.rs` (688L) → `chip_profiles`, `connection`, `flash`, `discovery`
- `runtime/universal/src/types.rs` (681L) → `capabilities`, `workload`, `output`, `error`, `compute_unit`
- `runtime/orchestration/src/workload_routing.rs` (675L) → `pattern`, `types`, `defaults`, `multi_gpu`
- `core/common/src/runtime_discovery.rs` (670L) → `client`, `cache`, `localhost`, `service`

#### Phase 2: Test coverage expansion (+48 new tests across 6 modules)
- +9 tests for `monitoring/reporting` (memory%, system info, resource monitoring)
- +8 tests for `monitoring/collection` (constructors, config, lifecycle)
- +10 tests for `federation/policy` (heartbeat, membership, capabilities)
- +7 tests for `capability_provider/provider` (accessors, capabilities, clone)
- +6 tests for `handler/core` (health, version, discovery, identity)
- +8 tests for `runtime_discovery/localhost` (discovery, filtering, health)

#### Phase 3: Cleanup
- All production code clean: zero `todo!()`, zero `unimplemented!()`, zero hardcoded IPs outside constants
- Fixed unfulfilled lint expectations and clippy warnings from refactoring

### Session S173-2 (Apr 3, 2026) — primalSpring Audit: Discovery Compliance + TS-01 + Unsafe Policy

#### Discovery compliance: P → C
- Evolved 5 config files: `TOADSTOOL_SONGBIRD_ENDPOINT` → `TOADSTOOL_COORDINATION_ENDPOINT` primary (with legacy fallback)
- Same pattern for `BEARDOG` → `SECURITY`, `NESTGATE` → `STORAGE`, `SQUIRREL` → `AI`
- CLI configurator: `SECURITY_ENDPOINT` + `TOADSTOOL_SECURITY_PORT` as primary env vars
- `integration/beardog/discovery.rs`: `SECURITY_URL` before `BEARDOG_URL`
- `distributed/beardog_integration/discovery.rs`: `COORDINATION_ENDPOINT` before `SONGBIRD_ENDPOINT`
- Error messages now reference capability-domain env vars, not primal names

#### TS-01 resolved: coralReef capability.discover migration
- `coral_reef_client.rs` now attempts Tier 1 coordination-plane discovery (`capability.discover("shader")`) via `CapabilityProvider::discover()` before filesystem probing
- Added `socket_path()` accessor to `CapabilityProvider` for downstream clients
- Discovery order: coordination-plane → env override → capability socket → ecoPrimals socket → legacy identity

#### Workspace `unsafe_code` policy documented
- `Cargo.toml` `[workspace.lints.rust]` annotated with rationale: `deny` (not `forbid`) at workspace because hardware crates need module-scoped `#[allow(unsafe_code)]`
- Per-crate `forbid` on all non-hardware roots (23 forbid + 20 deny = 43/43)
- Central containment via `hw-safe` crate documented

#### Quality gates
- All gates green: `cargo clippy --all-targets -D warnings`, `cargo fmt`, `cargo check`

### Session S173 (Apr 3, 2026) — Deep Debt Execution (6 Phases)

#### Phase 1: Hardcoding elimination
- Replaced 3 hardcoded `"0.0.0.0"` literals with `toadstool_common::constants::network::BIND_ALL_IPV4`
- Created `DEFAULT_DRI_CARD` constant, replaced 3 hardcoded `"/dev/dri/card0"` fallbacks
- Added capability-first `"shader"` socket scan before legacy `"coralreef"` scan in `coral_reef_client.rs`
- Replaced `unsafe { set_var }` in bench with `temp_env::with_var` closure

#### Phase 2: Smart refactoring (8 production files >650 LOC → submodules)
- `runtime/specialty/src/mainframe/as400.rs` (866L) → `compiler`, `jobs`, `terminal`, `connection`
- `runtime/gpu/src/universal.rs` (707L) → `detection`, `policy`, `execution`
- `management/monitoring/src/lib.rs` (705L) → `metric_types`, `collection`, `reporting`
- `core/toadstool/src/workload/mod.rs` (704L) → `validators` (per-domain validation functions)
- `distributed/src/cloud/federation.rs` (703L) → `discovery`, `policy`, `state`
- `distributed/src/beardog_integration/client_evolved.rs` (700L) → `errors`, `protocol`
- `core/common/src/universal_adapter/provider_registry.rs` (698L) → `registration`, `lookup`, `lifecycle`
- `auto_config/src/lib.rs` (698L) → `error`, `bootstrap`, `config_builder`, `system_summary`

#### Phase 3: Unsafe consolidation (101 → 89 unsafe blocks)
- Added `read_u64`/`write_u64` to `VolatileMmio` in hw-safe
- Migrated akida-driver DMA to `LockedMemory` + `vfio_dma` from hw-safe (35→25 blocks)
- Migrated nvpmu DMA to `LockedMemory` + `vfio_dma` from hw-safe (32→25 blocks)
- Migrated nvpmu `VfioBar0Access` volatile ops to `VolatileMmio`

#### Phase 4: Coverage expansion (+79 new tests across 5 modules)
- +14 tests for `provider_registry` (scoring, edge cases, lifecycle)
- +14 tests for monitoring crate (threshold boundaries, process isolation)
- +10 tests for auto_config (error variants, builder methods, system summary)
- +11 tests for federation (heartbeat rate limiting, staleness, capability aggregation)
- +30 tests for workload validators (all source variants, edge cases)

#### Phase 5: Production stub evolution
- Evolved 3 deployment no-ops (`deploy_coordination_integration`, `deploy_security_integration`, `deploy_storage_integration`) to verify capability socket existence at `$XDG_RUNTIME_DIR/biomeos/{capability}.sock`

#### Phase 6: Dependency hygiene
- Upgraded `config` 0.14→0.15, eliminating `base64` 0.21/0.22 duplication
- Fixed all clippy warnings (unfulfilled lint expectations, redundant closures, strict f64 comparisons)
- Remaining transitive duplicates (nix, rand, thiserror) are upstream-controlled
- All quality gates green: clippy, fmt, doc, tests

### Session S172-5 (Apr 2, 2026) — Capability-Based Discovery Compliance

#### primalSpring audit: ~105 foreign primal references evolved
- `ServiceDomainsConfig`: `songbird`→`coordination`, `beardog`→`security`, `nestgate`→`storage`, `squirrel`→`ai_processing`, `toadstool`→`compute` (all with `#[serde(alias)]`)
- `EndpointConfig`: same capability-domain rename pattern with `#[deprecated]` + `#[serde(alias)]`
- `EcosystemServices`: `songbird`→`coordination`, `beardog`→`security`, `nestgate`→`storage`, `squirrel`→`ai_processing`; boolean flags `beardog_enabled`→`security_provider_enabled`, `songbird_enabled`→`coordination_enabled`, `nestgate_enabled`→`storage_provider_enabled`
- `PrimalCapabilitiesConfig`: `songbird_endpoint`→`coordination_endpoint`, `squirrel_endpoint`→`ai_processing_endpoint`
- `SOCKET_FILENAME`: `beardog.sock`→`security.sock` (Tier 3 capability-domain socket per `PRIMAL_IPC_PROTOCOL.md`)
- DNS defaults: `songbird.{base}`→`coordination.{base}`, `beardog.{base}`→`security.{base}`, `nestgate.{base}`→`storage.{base}`, `squirrel.{base}`→`ai_processing.{base}`
- All env var lookups prioritize capability-domain names with legacy primal-name fallbacks
- 40 files changed, 313 insertions, 301 deletions
- All quality gates green: `cargo check`, `cargo fmt`, `cargo clippy -D warnings`, `cargo doc`, `cargo test` (0 failures)

### Session S172 (Apr 2, 2026) — Deep Debt Evolution Plan (6 Phases)

#### Phase 1: Production stubs → real implementations
- Evolved 6 distributed/ stubs: `validate_delegation_proof` (crypto_lock), `CachedResult` with TTL, `CloudCostTracker`/`CloudPerformanceTracker`, `update_node_health`, `UniversalJobProcessor::new()`
- Feature-gated `TRpcTransport::send_message` behind `tarpc-transport` feature
- Evolved CUDA "not implemented" to typed `ToadStoolError::runtime` with alternatives

#### Phase 2: Hardcoding → capability-based
- Created `CapabilityDomain` enum (7 variants: Security, Coordination, Storage, Compute, Routing, Intelligence, Monitoring) with `from_label()` for legacy primal name resolution
- Replaced ~30 hardcoded primal name sites across `capability_helpers.rs`, `paths.rs`, `ecosystem/types.rs`
- Routed hardcoded sysfs paths (`/dev/dri/card0`, PCI BDF, `/etc/hostname`) through `toadstool_sysmon` discovery
- Created `toadstool_sysmon::system::hostname()` module
- Migrated legacy fallback ports to `resolve_env_port()` helper

#### Phase 3: Unsafe evolution
- Created `LockedMemory` RAII type in hw-safe (AlignedAlloc + mlock/munlock, 5 tests)
- Replaced generic ioctl dispatch with typed helper functions in nvpmu/vfio.rs
- Wired BYOB `monitor_deployment_health` into background `tokio::spawn` task
- Evolved embedded placeholder macros with clearer `embedded-placeholder-impls` vs `embedded-hw` feature gating

#### Phase 4: Smart refactoring (3 large files → submodules)
- `cli/daemon/jsonrpc_server.rs` → extracted route handlers into `routes.rs`
- `core/toadstool/runtime.rs` → extracted engine management into `runtime/engine_registry.rs`
- `core/toadstool/byob/byob_impl/mod.rs` → extracted deployment lifecycle into `deployment_lifecycle.rs`

#### Phase 5: memmap2 migration
- Replaced hand-rolled `rustix::mm::mmap`/`munmap` in `hw-safe/safe_mmap.rs` with `memmap2::MmapRaw`
- Eliminated 4 unsafe blocks: mmap syscall (×2 paths), manual munmap Drop, unsafe Send/Sync impls
- Only 1 irreducible unsafe remains in safe_mmap.rs (`VolatileMmio::new`)
- Removed `map_with_flags`/`map_file` (unused externally); `MmapFailed` source → `std::io::Error`

#### Phase 6: Coverage expansion
- Added tests for 5 hw_learn handler files (apply, observe_distill, share_recipe, status, telemetry)
- Added 18 tests to `handler/transport.rs` (LoopbackTransport, happy path streaming, error paths)
- Fixed `ServiceType::from_capability("routing")` regression in ecosystem types test

### Session S171 (Apr 1, 2026) — Ember Absorption + Unsafe Evolution + Deep Debt

#### hw-safe consolidation (unsafe containment zone)
- Created `toadstool-hw-safe` crate: `SafeMmapRegion`, `VolatileMmio`, `AlignedAlloc` — single crate for all hardware unsafe primitives
- Migrated `akida-driver/backends/mmap.rs` to `SafeMmapRegion` — zero unsafe in mmap.rs
- Migrated `nvpmu/bar0.rs` to `SafeMmapRegion` + `VolatileMmio` — zero hand-rolled volatile
- Migrated `gpu/backends/cpu.rs` and `gpu/memory/pinned.rs` to `AlignedAlloc` — zero unsafe in both
- Added `// SAFETY:` comments to all remaining `output_from_ptr` ioctl impls (nvpmu, akida, hw-learn)

#### Ember absorption — toadStool-native hardware lifecycle
- Rewrote `GpuFirmwareProxy` → `GpuFirmwareAccess`: direct BAR0 Falcon register reads via `nvpmu::Bar0Access` (FECS `0x409000`, GPCCS `0x41A000`, PMU `0x10A000`). Zero external primal dependency.
- Evolved `glowplug_client.rs` from coral-ember JSON-RPC proxy to toadStool-native ember service: PCI sysfs enumeration, `driver_override` + rebind for personality swaps. Zero coral-ember dependency.
- Updated JSON-RPC handler `ember_list`/`ember_status` to use synchronous local service.

#### glowPlug/ember subsystem (hardware-agnostic)
- Created `toadstool-ember` crate: `ResourceHandle`, `MetadataStore`, `HeldResource`, `LendReceipt`, `SwapJournal` — hardware-agnostic device holder
- Created `toadstool-glowplug` crate: `DeviceId`, `DevicePersonality`, `DeviceSlot`, `FirmwareInterface`, `HealthProbe`, `DeviceDiscovery`, `SwapOrchestrator` — hardware-agnostic device lifecycle
- GPU-specific implementations in `crates/runtime/gpu/src/glowplug/`: `GpuPersonality`, `GpuDiscovery`, `GpuFirmwareAccess`

#### Hardcoding evolution
- TCP bind addresses → `TOADSTOOL_BIND_ADDRESS` env var (`jsonrpc_server.rs`, `unibin/execution.rs`)
- Gate ID → `TOADSTOOL_GATE_ID` over `HOSTNAME`; load balancer self-node → `self_node_id()`
- Network configurator: extracted 12+ magic numbers to named constants, env-overridable

#### Documentation
- All ~400 missing doc warnings resolved across `distributed` crate. `#![allow(missing_docs)]` removed.
- Documented `songbird_integration/` (12 files), `cloud/` (19 files), and 15+ remaining modules.

#### Quality
- `cargo check --workspace`: clean. `cargo test`: all passing. Zero clippy warnings.

### Session S170 (Mar 31, 2026) — Concurrent Test Evolution + Deep Debt

#### Deep debt cleanup
- Fixed 16+ pre-existing test failures (stale env vars, Docker degradation, policy deny-by-default)
- Eliminated test sleeps: cache TTL tests use `tokio::time::Instant` with `start_paused`, daemon polls instead of sleeping, runtime_bridge uses exponential backoff
- Cleaned stale Deep Debt comments from production code
- Production `configurator/core.rs` uses `resolve_capability_port()` instead of hand-rolled env vars
- Verified IPC compliance against wateringHole matrix

### Session S169 (Mar 31, 2026) — Primal Overstep Cleanup + Deep Debt Evolution

#### Primal overstep cleanup
- Removed Ollama handler (AI → Squirrel's domain); removed shader compile proxy (compilation → coralReef; **`shader.dispatch`** retained)
- Removed science domains relay (ecology / discovery / deploy → biomeOS)
- Removed HTTP server stack from server + cli (`handlers/`, `routes.rs`, `lifecycle.rs`, `server.rs` → Songbird); dropped **axum** / **tower** / **tower-http** from server + cli `Cargo.toml`s
- Removed **hyper** / **tower** from distributed + analytics; removed **pyo3** from workspace (FFI conflicts with ecoBin v3.0)
- Removed **gbm** from display (C dep via wayland-sys); **linfa** from performance (ML → barraCuda / Squirrel); removed unused **hmac** and **indicatif**

#### Deep debt evolution
- **`ports.rs`**: removed deprecated primal-named fallbacks; pure capability-based discovery
- **`network.rs`**: removed HTTP-centric constants, `DEFAULT_COORDINATION_ENDPOINT`, WebSocket, Consul/etcd remnants
- **`InMemoryAuthBackend`** mock isolated to **`#[cfg(test)]`** (no mock ed25519 signatures in production)
- **`embedded/types.rs`**: smart split (1123 lines → 4 modules: job, toolchain, interfaces, tests)
- Standardized workspace dependency inheritance (**`url`**, **`futures`**, **`clap`** → `workspace = true`)
- Replaced `/tmp` hardcoding with **`std::env::temp_dir()`** and XDG conventions across 6+ files
- Embedded programmer/emulator stubs behind feature **`embedded-placeholder-impls`** with proper error types
- **Service discovery** fallback: localhost TCP → Unix socket–first (`$XDG_RUNTIME_DIR/ecoPrimals/{capability}.sock`)
- **`federation.rs`**: verified **0** unwraps in production code (all 40 unwraps are test-only)

### Session S168 (Mar 30, 2026) — Sovereign Shader Pipeline + Clippy Zero-Warning + Async Auth

#### `shader.dispatch` JSON-RPC method (ludoSpring V35 / coralReef Iter 70 gap closure)
- Implemented `shader.dispatch` — closes the compile→dispatch→readback E2E gap for the sovereign shader pipeline
- Accepts compiled GPU binary via base64 string, JSON u8 array, or nested `compile_result` object (zero-friction pipeline chaining from coralReef's `shader.compile.wgsl`)
- Routes to GPU via VFIO/DRM through coralReef's `compute.dispatch.execute`
- Thermal safety check, job tracking (reuses `compute.dispatch.{status,result}`), configurable `readback`
- Registered in semantic method registry (`shader.dispatch` → `shader_dispatch`), literal router, Songbird capability registration
- 18 new tests (16 unit + 2 handler-level routing/discoverability)
- New file: `crates/server/src/pure_jsonrpc/handler/dispatch/shader_dispatch.rs`

#### Full workspace clippy zero-warning
- `cargo clippy --workspace --all-targets -- -D warnings`: 0 warnings (was ~120+)
- Fixed: `redundant_clone` (63), `default_constructed_unit_structs` (18), `float_cmp` (8), `needless_collect` (8), `derive_partial_eq_without_eq` (5), `manual_mul_add` (5), `string_lit_as_bytes` (3), `needless_pass_by_value` (2), plus misc
- Refactored `discovery_engine::with_defaults()` to use `vec![]` with `#[cfg()]` (eliminating `vec_init_then_push`)

#### Async-first auth_backend
- `BearDogBackend::sign_payload()` and `public_key()` evolved from sync (per-call `thread::scope` + `block_on`) to native `async fn`
- `AuthBackend` trait methods now async; all call sites and tests updated
- Eliminates per-call thread spawn and runtime construction overhead

#### Server connection zero-copy
- `pure_jsonrpc/connection.rs`: raw JSON-RPC path from `to_vec()` to `Cow::Borrowed` (zero-copy for Unix + TCP)

#### Coverage expansion round 2 (11 files: 0% → covered)
- `error.rs`, `types/configs/management.rs`, `types/emulation.rs`, `embedded/dos.rs`, `cross_compilation.rs`, `mainframe/{ibm,vax,as400}.rs`, `emulator_impls.rs`, `programmer_impls.rs`

#### Quality gates
- `cargo fmt --all -- --check`: 0 diffs
- `cargo clippy --workspace --all-targets -- -D warnings`: 0 warnings
- `cargo check --workspace`: clean
- All tests passing, 0 failures

### Session S166 (Mar 29, 2026) — Deep Debt Evolution + Dependency Sovereignty

#### Capability-based discovery (breaking pattern change)
- All hardcoded primal names (`beardog`, `songbird`, `nestgate`, `squirrel`) deprecated in favor of capability IDs (`crypto`, `coordination`, `storage`, `routing`)
- New `resolve_capability_socket_fallback(capability, env)` with precedence: `BIOMEOS_{CAP}_SOCKET` → legacy env → `{capability}.sock`
- `ecosystem::capabilities` module with `COORDINATION`, `CRYPTO`, `STORAGE`, `ROUTING` constants

#### Dependency sovereignty (crypto → BearDog, HTTP → Songbird)
- `ed25519-dalek` removed from `toadstool` core and `toadstool-cli` — signing delegated to BearDog via `crypto.sign` JSON-RPC, verification via `crypto.verify`, public key via `crypto.public_key`
- `AuthBackend` trait extended with `sign_payload()` and `public_key()` methods; `BearDogBackend` implements via RPC, `InMemoryAuthBackend` provides test mocks
- `regex` removed from `toadstool` core — `check_patterns()` uses case-insensitive `str::contains()`; default `ValidationRules` patterns converted from regex to literal strings
- `parking_lot` removed from `toadstool-runtime-orchestration` — replaced with `std::sync::RwLock`
- `hmac` removed from `toadstool-distributed` (unused)
- HTTP transport (`HttpTransport::send_message`) delegates to Songbird via `comms.http_forward` JSON-RPC over coordination socket
- `mdns-sd` retained as feature-gated (`mdns`) cold-start discovery — appropriate for bootstrap

#### Workspace lint cleanup
- 29 `lib.rs` files cleaned of redundant `#![allow(clippy::...)]` duplicating workspace `[lints]`
- Blanket `#![allow(clippy::nursery)]` removed from `server` and `cross-substrate-validation`

#### Production stub completion
- `crypto_lock/access_control/manager.rs`: `load_permissions()` reads from JSON, `validate_delegation_request()` enforces holder match, delegation depth, time bounds, feature/geography subsets, resource limits
- `SubstrateConfig::validate()` checks power budget, fallback order, capability lists; `build()` returns `Result`

#### Smart refactoring (7 production files → module directories)
- `server/resource_validator.rs` (986L), `auto_config/ecosystem.rs` (851L), `gpu/engine/mod.rs` (744L), `display/capabilities.rs` (735L), `distributed/types/resources.rs` (725L), `infant_discovery/engine.rs` (715L), `universal/substrate.rs` (717L) — all new files under 400 lines

#### Documentation cleanup
- 6 root session trackers archived to `ecoPrimals/infra/wateringHole/fossilRecord/toadstool/` with `_S166` suffix (STATUS, EVOLUTION_TRACKER, QUICK_REFERENCE, SOVEREIGN_COMPUTE, SPRING_ABSORPTION_TRACKER, BREAKING_CHANGES)
- Root docs reduced to: README, CHANGELOG, CONTEXT, DOCUMENTATION, DEBT, NEXT_STEPS, LICENSE
- Stale `[[bench]]` stanzas removed (testing, secure_enclave)

#### Quality gates
- `cargo check --workspace --all-targets`: Clean
- `cargo fmt --all`: Clean
- `cargo clippy --workspace --all-targets`: 0 new warnings
- All tests passing, 0 failures

### Session S164 (Mar 29, 2026) — Dependency Dedup + Coverage Expansion + Smart Refactoring

#### Dependency deduplication (build time reduction)
- `linfa` 0.7 → 0.8, `ndarray` 0.15 → 0.16 in management/performance and management/analytics — eliminates ndarray/approx duplicate compilations
- `mockall` 0.11 → 0.12 in integration/primals — eliminates mockall duplicate
- `env_logger` 0.10 → 0.11 in 3 dev-deps (management/performance, security/sandbox, security/policies) — eliminates env_logger duplicate

#### Smart refactoring (5 files → directory modules)
- `execution.rs` (766L) → `execution/mod.rs` (519L prod) + `execution/tests.rs` (247L). 17 tests pass
- `capabilities.rs` (767L) → `capabilities/mod.rs` (591L prod) + `capabilities/tests.rs` (176L). 92 tests pass
- `beardog_integration/client.rs` (744L) → `client/mod.rs` (504L prod) + `client/tests.rs` (240L). 19 tests pass
- `ecosystem/mod.rs` (751L) → `mod.rs` (52L prod) + `tests.rs` (701L). 44 tests pass
- `integration_impl.rs` (854L) → 734L prod + `integration_impl_tests.rs` (121L). 4 tests pass

#### Coverage expansion (+94 new tests across 7 modules)
- `resource_validator.rs` 20% → ~75%: 19 new tests (identify_gaps, generate_warnings, query_system_capabilities, validate_availability)
- `primal_integration/discovery.rs` 57% → 88%: 21 new tests (filesystem, kubernetes, docker-compose, registry, mdns discovery paths)
- `universal/scheduler/execution.rs` 45% → 99%: 25 new tests (execute_native, execute_wasm, execute_primal, execute_biome_os, discover_self_ip)
- `cloud/orchestrator/mod.rs` 43% → 100%: 6 new tests (multi-cloud, cloud-burst, federation, HIPAA compliance fallback)
- `auto_config/ecosystem.rs` 68% → ~85%: 17 new tests (capability endpoints, assemble_discovered_services, local/wellknown discovery)
- `client/core.rs` 54% → ~85%: 18 new tests (health_check, get_cluster_status, cancel_execution, wait_for_completion, auth headers)
- `pure_jsonrpc/handler/dispatch.rs` 40% → ~70%: 13 new tests (dispatch_capabilities, submit modes, status/result, forward)

#### Quality gates
- `cargo fmt --all -- --check`: 0 diffs
- `cargo clippy --workspace --all-targets -- -D warnings`: 0 warnings
- All tests passing

### Session S162 (Mar 21, 2026) — Coverage Expansion + Code Quality

#### Coverage expansion (81.64% → 82.81%, +98 tests)
- 3 new integration test files targeting worst coverage gaps: `barracuda.rs` (0%→covered), `science_domains.rs`, `dispatch.rs`, `transport.rs`, `hw_learn/auto_init.rs`, `tarpc_server.rs`, `unibin`, `resource_validator.rs`
- `coverage_s162_barracuda_science_domains_tests.rs` (44 tests) — barracuda science methods, ecology offload, discovery/deploy domain, dispatch paths, transport validation, semantic dispatch, provenance
- `coverage_s162_resource_validator_tests.rs` (7 tests) — serialization round-trips, error variant coverage
- `coverage_s162_hwlearn_tarpc_unibin_tests.rs` (47 tests) — hw_learn handler routes, tarpc workload lifecycle, compute aliases, GPU/gate/ollama/shader/silicon handlers, unibin helpers

#### Coverage script fix
- `scripts/run-coverage.sh`: `--skip performance` → `--skip "performance_bench" --skip "slow"` — was over-aggressively skipping ~360 lines of `testing::performance` module tests

#### License compliance sweep
- 32 `AGPL-3.0-or-later` → `AGPL-3.0-only` in `showcase/` (15 `src/main.rs` + 15 `Cargo.toml`) and `contrib/mesa-nak/` (2 `.rs` files)
- 6 stale SPDX headers in `crates/` `.rs` files (`dispatch.rs`, `science/mod.rs`, `hw_learn/mod.rs`, `auto_init.rs`, `unibin/mod.rs`, `workload_health.rs`)

#### Code quality
- Last production `unwrap()` evolved: `workload_health.rs` `push` + `last().cloned().unwrap()` → `push(clone)` + return directly
- Zero `TODO`/`FIXME`/`HACK` in production code (verified)
- Zero `once_cell` usage (all `std::sync::LazyLock`)
- All quality gates green: fmt (0 diffs), clippy (0 warnings), doc (0 warnings), test (0 failures)

### Session S161 (Mar 21, 2026) — Deep Debt Execution + License Compliance

#### License
- Workspace license: **`AGPL-3.0-only`** (was `AGPL-3.0-or-later`) in root `Cargo.toml`, per wateringHole `STANDARDS_AND_EXPECTATIONS.md`
- **1,901** SPDX identifiers updated to `AGPL-3.0-only` across Rust sources

#### Refactoring — large production files (10 modules, all under 800 lines)
- `sysmon/gpu.rs`, `infant_discovery/sources.rs`, `crypto_integration/client.rs`, `unified_memory/buffer.rs`, `display/ipc/client.rs`, `biomeos_integration/agents.rs`, `agent_backend_evolved.rs`, `execution.rs`, `vector_ops.rs`, `distributed/types/jobs.rs` — split into coherent directory modules

#### Stubs & errors
- `emulator_impls.rs`: evolved to `SystemError::NotSupported`
- `transport.rs`: `ProtocolError` variants for HTTP/tRPC; transport unit tests updated for evolved messages

#### Hardcoding evolution
- `hosting/recursive.rs`: URL construction via `http_url()` helper
- `protocols/config.rs`: Consul and related URLs via named constants

#### Unsafe reduction
- `nvpmu/vfio.rs`: struct-to-bytes — replaced `from_raw_parts` slice with safe field-by-field `to_ne_bytes()` serialization

#### Coverage
- `byob_impl`: failure paths, health monitoring
- `agent_backend`: CRUD, serde round-trips
- `auto_init`: `dry_run`, edge cases

#### Tests & lints
- `distributed/types/jobs/tests.rs`: removed unfulfilled `float_cmp` lint expectations
- Transport tests: assertions aligned with `ProtocolError` messages

#### Quality gates
- `cargo check`, `cargo fmt`, `cargo clippy` (0 warnings), `cargo doc`, `cargo test` (0 failures) — all PASS

### Session S160 (Mar 20, 2026) — Deep Execution + Coverage Expansion

#### Test Fixes (9 broken tests → 0 failures)
- Fixed `test_detect_neuromorphic_platforms` false assertion on Akida-equipped hardware — now hardware-agnostic
- Fixed 7 nested-runtime panics in `unibin_execution_coverage_tests.rs` (`#[tokio::test]` + `Runtime::new()` → `#[test]` + `thread::spawn` + `Builder::new_current_thread()`)
- Fixed 2 transport test assertions after TRpc error message update ("pending Phase 3")

#### Coverage Expansion (+49 new tests → 21,275 total, 0 failures)
- `resources/types.rs`: 17 tests — validate, defaults, serde round-trips, `is_empty()`
- `security/policies/types.rs`: 14 tests — PolicyCondition/Action/ViolationAction variants, serde
- `security/sandbox/types.rs`: 12 tests — defaults, enum serde, SandboxStatus equality
- `properties/property_impls.rs`: 6 tests — RoundTripProperty success/failure, ShrinkStrategy debug

#### Hardcoding Evolution
- Akida detection: 6 magic numbers → `AKIDA_*` named constants + `make_akida()` closure
- BearDog config: magic timeouts → named constants, `/tmp` → `std::env::temp_dir()`
- Resource validator: CPU/network/GPU magic numbers → named constants
- Cargo profiles: consolidated `.cargo/config.toml` → `Cargo.toml` single source of truth

#### Dependency & Quality
- Removed dead `procfs` dep from 3 crates
- 2 bare `#[ignore]` → `#[ignore = "reason"]` (OpenCL, Vulkan)
- Updated STATUS.md, DEBT.md, CHANGELOG.md

### Session S159d (Mar 18, 2026) — Multi-Unit Routing Engine + Sysfs Silicon Discovery
- **`compute.route.multi_unit` JSON-RPC handler**: Takes workload array of `(op, tolerance)` pairs, consults performance surface, builds `MultiUnitRoutingPlan`. Surface-data mode picks highest-throughput unit meeting tolerance; heuristic mode (no data) routes RT cores for spatial, ROPs for scatter, TMUs for lookups, tensor cores for loose-tolerance matmul. Every decision has shader-core fallback.
- **Sysfs silicon discovery**: `GpuDevice::silicon_capabilities()` in `toadstool-sysmon` uses PCI device ID tables for precise TMU/ROP counts. Covers Volta, Turing, Ampere, Ada (NVIDIA), RDNA 2/3 (AMD), and Intel.
- **Semantic registry**: `compute.route.multi_unit` registered.
- **Tests**: 9 handler tests + 5 sysmon tests. All workspace clippy -D clean.
- **Specs**: Phase B marked COMPLETE, Phase C engine marked LANDED in `ALL_SILICON_PIPELINE.md`.

### Session S159c (Mar 18, 2026) — Silicon Discovery + Performance Surface Handlers
- **Silicon probe**: `probe_silicon_capabilities()` auto-populates `SiliconCapabilities` on every wgpu adapter init. Detects NVIDIA tensor/RT core generation, AMD RDNA 2/3 RT, estimates TMU/ROP counts, infers video encoder and graphics pipeline units.
- **`compute.performance_surface.{report,query,list}`**: Springs report measured `(op, unit, precision, throughput, tolerance)` data. Query returns highest-throughput unit meeting tolerance with shader-core fallback. List enumerates all recorded operations and units.
- **Semantic registry**: 3 new `compute.performance_surface.*` mappings.
- **Tests**: 5 silicon probe tests (RTX 4090, Titan V, Intel iGPU, AMD RDNA3, CPU), 5 handler tests.

### Session S159b (Mar 18, 2026) — All-Silicon Pipeline Foundation
- **`SiliconUnit` enum** (9 variants): ShaderCore, TensorCore, RtCore, TextureUnit, Rop, Rasterizer, DepthBuffer, Tessellator, VideoEncoder — each a distinct compute unit on the GPU die.
- **`TensorCoreGen`/`RtCoreGen`**: Generation-specific capability enums (Volta→Hopper, Turing→Ada).
- **`SiliconCapabilities`**: Per-GPU silicon report (attached to `GpuAdapterInfo`).
- **Performance surface types**: `PerformanceMeasurement`, `PerformanceSurfaceEntry`, `RoutedOperation`, `MultiUnitRoutingPlan`.
- **`SubstrateCapabilityKind`**: 7 new fixed-function unit variants.
- **Specs**: `specs/ALL_SILICON_PIPELINE.md` created. `specs/README.md` rewritten for compute trio and all-silicon scope.
- **Tests**: 12 unit tests. All workspace clippy -D clean.

### Session S159 (Mar 18, 2026) — Deep Audit & Execution
- Deep audit against wateringHole standards. 694+ missing_docs filled. 3 build errors fixed.
- JSON-RPC → `domain.verb` standard. Hardcoded primal names → capability-based.
- Zero-copy expanded (`Arc<str>`). Production stubs eliminated. All unsafe `env::set_var` → `temp_env`.

### Session S156 (Mar 16, 2026) — Full Codebase Audit + Specialty Resurrection

#### runtime-specialty Resurrected (167 compile errors → 0)
- Aligned all core type usage (ExecutionResponse, ExecutionRequest, ExecutionStatus, WorkloadType, RuntimeCapabilities) with current toadstool-core definitions
- Fixed `Arc<dyn>` vs `Box<dyn>` adapter maps, `execution_id` vs `workload_id`, `Failed { error: Cow }` semantics
- Renamed 40+ enum variants to UpperCamelCase with `#[serde(rename)]` wire compatibility
- Resolved glob re-export ambiguities in `types/` module tree
- Made private mainframe fields `pub`, added Debug bounds to trait objects
- Rewrote both integration test files (`legacy_config_tests.rs`, `legacy_types_tests.rs`) against current API

#### Standards Compliance
- Dispatch 5000ms magic number → `DISPATCH_DEFAULT_TIMEOUT` named constant
- `unreachable!()` in `nvpmu/dma.rs` → `Err(NvPmuError::Hardware(...))`
- 5 nvpmu register doc-link bracket escapes, 2 specialty HTML `dyn` tag escapes
- `needless_return` in `distributed/security_provider/factory.rs`
- Unused `CudaStream` import removed from GPU cuda_impl

#### Cleanup
- Deleted 5,950 `.profraw` files (2.2 GB) and stale `target/` (15.2 GB)
- Removed 2 orphan CSV files at root
- 21,156 tests (0 failures, 222 ignored) — all 56 crates green

### Session S144 (Mar 10, 2026) — Last Mile Deep Debt

#### PCIe Switch Topology
- **`pcie_topology.rs`** (`toadstool-sysmon`): `PciBridge`, `GpuPairTopology`, `PcieTopologyGraph` — sysfs parent bridge chain discovery, shared switch detection, contention-aware bandwidth estimation for multi-GPU daisy-chain arrays
- **`PcieLink` enriched**: `via_switch` (shared bridge), `hops` (switch hop count), `contention_factor` (fan-out contention 1.0–0.25)
- **`WorkloadRouter::route_multi_gpu()`**: Topology-aware multi-GPU placement — selects GPU groups sharing PCIe switches for fast P2P communication
- **`MultiGpuPlacement`**: Struct with `gpu_indices`, `shared_switch`, `min_interconnect_bps`

#### Deprecated API Migration (20+ files)
- `primals::TOADSTOOL` → `primal_identity::PRIMAL_NAME` in 7 files (server, cli, config, display, sandbox)
- `primals::BEARDOG` → `capabilities::CRYPTO` in 5 files (distributed, integration/beardog)
- `primals::SONGBIRD` → `capabilities::COORDINATION` in 2 files (distributed/songbird)
- `primals::NESTGATE` → `capabilities::STORAGE` in 2 files (integration/nestgate)
- `EnvironmentConfig` deprecated fields → direct env var lookups in 2 files (server config, scheduler)
- `get_socket_path_for_service` → `get_socket_path_for_capability` in nestgate client
- `well_known::BEARDOG` → `capabilities::CRYPTO` in beardog client
- All `#[allow(deprecated)]` removed from migrated sites

#### Dead Code Audit (47 instances)
- All `#[allow(dead_code)]` upgraded to `#[allow(dead_code, reason = "...")]` with explicit justification
- Categories: VFIO hardware registers, kernel ABI structs, serde-required fields, DRM modesetting pipeline, OpenCL/Vulkan constructors, future-phase placeholders

#### Ignored Test Evolution
- **`slow-tests` feature flag**: `auto_config`, `cli`, `testing` crates — `#[cfg_attr(not(feature = "slow-tests"), ignore = "...")]`
- **`gpu_guards` module** (`toadstool-testing`): `is_wgpu_safe()`, `wgpu_skip_reason()`, `detect_nvidia_proprietary()` — safe wgpu test skipping on NVIDIA proprietary drivers (SIGSEGV during device teardown)

#### coralReef Multi-Device Compile
- `MultiDeviceCompileRequest`, `DeviceTarget`, `MultiDeviceCompileResponse` types
- `compile_wgsl` evolved with `target_device` parameter for per-GPU ISA optimization
- New `compile_wgsl_multi` method for array compilation
- `shader.compile.wgsl.multi` JSON-RPC endpoint wired (both dot and snake_case)

### Session S152 (Mar 13, 2026) — Sovereign Infrastructure Complete
- `compute.dispatch.submit/status/result/capabilities` (Gap 1)
- `SOVEREIGN_BINARY_PIPELINE = true`
- `GpuGen` enum + multi-arch register classification (Gap 5)
- Multi-GPU parallel `auto_init_all` (Gap 12)
- Huge page DMA (`MAP_HUGETLB` 2MB/1GB)
- MSI-X / eventfd completion for VFIO
- `GpuPowerController` — reset (FLR), power state management
- `extern "C"` elimination → `rustix` `DrmIoctl`
- OS keyring: D-Bus SecretService + macOS Keychain (Gap 8)
- Cross-gate GPU pooling: `RemoteDispatcher` (Gap 9)
- Mock hardware layers: `MockV4l2Device` + `MockVfioDevice` (Gap 7)
- Unsafe audit: SAFETY documentation complete

### Session S151 (Mar 12, 2026) — Sovereign Debt Closure
- `RegisterSnapshot` + `apply_with_recovery` (Gap 3: error recovery)
- `DmaAllocator` + `DmaBuffer` — page-aligned, mlock'd, IOMMU-mapped (Gap 4)
- Unified PCI discovery with `PciFilter` and vendor constants (Gap 6)
- Thermal safety enforcement: `check_thermal_for_bdf()`, `gpu.telemetry` (Gap 10)
- VFIO bind/unbind automation with DRM/IOMMU safety (Gap 11)
- V4L2 unsafe reduction: 6 `MaybeUninit` → `Default::default()`

### Session S150 (Mar 12, 2026) — Sovereign Compute Gap Closure
- `VfioBar0Access` — full VFIO lifecycle for NVIDIA GPUs
- BAR0 udev permissions (`nvpmu::permissions`)
- `setup-gpu-sovereign.sh` script
- nvpmu recipe deduplication (delegates to hw-learn `RecipeApplicator`)
- Live BAR0 apply via `compute.hardware.apply`
- Auto-init knowledge→init wiring (Gap 5)

### Session S149 (Mar 12, 2026) — Deep Debt Evolution
- Credential chain complete, handler refactored
- Clippy clean, pedantic across workspace

### Session S148 (Mar 12, 2026) — Secret Audit Hardening
- `SecretString` credential chain: env → file → security provider
- Secret scan CI gate

### Session S147 (Mar 12, 2026) — hw-learn Sovereign Pipeline
- `compute.hardware.*` JSON-RPC methods: observe/distill/apply/share/status
- `RegisterAccess` bridge: nvpmu `Bar0Access` → hw-learn
- `FirmwareInventory` in `gpu.info`

### Session S146 (Mar 10, 2026) — Deep Evolution
- PCIe topology API stabilized
- Industry GPU parity for neuralSpring

### Session S145 (Mar 10, 2026) — Spring Absorption Evolution
- Cross-spring absorption iteration for hotSpring/neuralSpring
- Updated spring pinning table

### Session S141 (Mar 10, 2026) — Deep Debt Evolution & Pedantic Sweep

#### Clippy Pedantic (120+ fixes, 10 crates)
- **`--all-targets` now passes workspace-wide** including test code
- Fixed categories: doc backticks (30+), `#[must_use]` (9), Result simplification (8), unused async (12), raw string hashes (7), float_cmp (15), HashMap::default→new (7), identical match arms (6), struct_excessive_bools (5), similar_names, items_after_statements, PI constant, case-insensitive extension checks, and 20+ other pedantic lints
- All suppressions use `#[expect(..., reason = "...")]` pattern

#### Sovereignty Evolution
- `deploy_graph_status` evolved from hardcoded 5-primal array to runtime socket directory scan
- `ecology_offload` evolved from hardcoded `airspring.sock` to `get_socket_path_for_capability(ECOLOGY)`
- `"barracuda::*"` API metadata evolved to `capabilities::ACTIVATIONS`, `capabilities::RNG`, `capabilities::SPECIAL_FUNCTIONS`
- Shader pipeline responses evolved from `"coralreef_native"` / `"coral_reef_available"` to `capabilities::SHADER_COMPILE_NATIVE` / `"native_compiler_available"`
- 6 new constants added to `interned_strings::capabilities` module

#### Zero-Copy Evolution
- `Vec<u8>` → `bytes::Bytes` in 6 GPU/runtime types: `ComputeBuffer::data`, `UniversalKernel::Binary::data`, `WorkloadResult::outputs`, `CompiledKernel::binary`, `KernelInput::data`, `KernelOutput::buffers`
- All instantiation sites updated: cpu_resource, compiler, frameworks, examples

#### Fixes
- Flaky test `test_concurrent_resource_monitoring_events` — barrier synchronization with subscribe-before-start pattern
