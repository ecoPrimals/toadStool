## [Unreleased] - February 21, 2026 (Session 31h — Deep Debt Polish)

### Clippy Clean Sweep (Session 31h)

- **Barracuda** — Resolved all 5 clippy warnings:
  - `svd_gpu.rs`: Removed unnecessary `&` on already-borrowed `device` references
  - `lattice/dirac.rs`: `sum % 2 == 0` → `sum.is_multiple_of(2)`
  - `bio/rf_inference.rs`: `(total + 255) / 256` → `total.div_ceil(256)`

- **Akida-driver** — Resolved both clippy warnings:
  - `capabilities.rs`: `.map().unwrap_or_else()` → `.map_or_else()`
  - `vfio.rs`: Extracted `PollConfig` struct from 8-argument `poll_register()` function

### Dead Code Audit (Session 31h)

- **33 files audited** across barracuda for `#[allow(dead_code)]` accuracy
- **Removed 6 incorrect annotations** from actually-used items:
  - `FheFastPolyMul`, `FhePointwiseMul`, `FheIntt` structs (used in tests+production)
  - `FheIntt::inv_n` field (used in compute scaling)
  - `Lookahead::alpha` field (used in tensor update)
- **Removed 2 dead functions**:
  - `qr.rs::mat_approx_eq` — unused test helper (tests use `approx_eq`)
  - `nonzero/compute.rs::read_buffer_u32` — duplicate of `WgpuDevice::read_buffer_u32`
- **Promoted dead `wgsl_shader()`** in `view.rs` to `pub const WGSL_VIEW`
- **22 annotations confirmed legitimate** — `device` fields and `wgsl_shader()` methods
  reserved for future GPU acceleration paths

### Production Code Quality Verification (Session 31h)

- **Zero unwrap() in production**: All high-count `unwrap()` calls verified to be
  exclusively in `#[cfg(test)]` blocks across core, runtime, and CLI crates
- **Zero clippy warnings**: Workspace fully clean except 2 deliberate `expect()` calls
  in unsafe memory management (NonNull validation, Layout in Drop)
- **Zero TODOs/FIXMEs/HACKs**: Only 1 research TODO in akida-reservoir-research

## [Unreleased] - February 21, 2026 (Session 31g — Deep Debt Evolution)

### Orphan Shader Integration (Session 31g)

- **ESN GPU kernels** — Wired `esn_reservoir_update.wgsl` and `esn_readout.wgsl`
  as constants (`WGSL_RESERVOIR_UPDATE`, `WGSL_READOUT`) in `esn_v2.rs`.
  Provenance: hotSpring v0.6.0 Stanton-Murillo transport.

- **Random Forest GPU inference** — New `RfBatchInferenceGpu` wrapper for
  `rf_batch_inference.wgsl` (SoA layout, f64 thresholds, one thread per
  sample×tree pair). Provenance: wetSpring handoff v5.

- **HMM forward f32** — Wired log-domain f32 HMM forward shader as
  `WGSL_HMM_FORWARD_LOG_F32` constant in `ops/bio/hmm.rs`. Complements
  existing f64 batch forward.

- **Scaled dot-product attention** — Wired single-kernel prototype shader as
  `WGSL_SDPA_SINGLE_KERNEL` constant alongside production multi-pass impl.

- **Optimizer shaders** — Wired `bfgs_update.wgsl` + `batch_gradient.wgsl`
  as constants in `optimize/bfgs.rs`; `simplex_ops.wgsl` in `nelder_mead_gpu.rs`.

### Linear Algebra (Session 31g)

- **`LinSolveF64`** — GPU Gaussian elimination with full f64 precision via
  `linsolve_f64.wgsl`. For ill-conditioned systems (κ > 10⁶).

- **`InverseF64`** — GPU Gauss-Jordan matrix inverse (f64) via `inverse_f64.wgsl`.
  Optimized for small–medium matrices (N ≤ 32).

### Safety & Code Quality (Session 31g)

- **Unsafe audit** — All `unsafe` blocks in `runtime/gpu` verified: minimal scope,
  SAFETY comments documenting invariants, validation before pointer use.
  Extracted duplicated `PINNED_ALIGNMENT` constant in `pinned.rs`.

- **Production panic audit** — Confirmed zero `panic!()` calls in library
  production code; all 50+ panics are in `#[cfg(test)]` blocks.

- **Hardcoded IP/port audit** — All `localhost` references in production code
  use env-var-with-defaults pattern (e.g. `TOADSTOOL_BIND_HOST`). RFC 1918
  ranges are standard network config constants.

### Executor Completeness (Session 31e)

- **GPU executor** — Wired all remaining MathOp variants: `Pow` (scalar extraction from
  second input → `pow_wgsl`), `Max` / `Min` (elementwise CPU fallback pending GPU kernel),
  `Squeeze`, `Unsqueeze`, `Broadcast`, `Concat`, `Split` (all via existing Tensor API).
  Conv2D/MaxPool2D/AvgPool2D now return honest `NotImplemented` instead of generic fallthrough.

- **CPU executor** — Wired all remaining ops: `Softmax` (numerically stable),
  `BatchMatMul` (delegating to existing matmul logic), `Reshape`, `Squeeze`, `Unsqueeze`,
  `Transpose` (2D data rearrangement), `Broadcast`, `Concat`, `Split`. Conv ops return
  honest `NotImplemented`.

### Orphan Shader Wiring

- **5 new GPU op wrappers** connecting previously orphan WGSL shaders to Rust APIs:
  - `BatchIprGpu` (spectral) — Inverse Participation Ratio for eigenvector localization
  - `LocusVarianceGpu` (bio) — Per-locus allele frequency variance (FST decomposition)
  - `PairwiseHammingGpu` (bio) — Pairwise Hamming distance for N sequences
  - `PairwiseJaccardGpu` (bio) — Pairwise Jaccard distance for pangenome PA matrices
  - `SpatialPayoffGpu` (bio) — Spatial Prisoner's Dilemma payoff stencil (Moore neighborhood)
  - `BatchFitnessGpu` (bio) — EA batch linear fitness evaluation

### Shader Improvements

- **Elementwise binary shader** — Extended `elementwise_binary.wgsl` to support
  `Pow(4)`, `Max(5)`, `Min(6)` operations in addition to existing Add/Sub/Mul/Div.

### Code Quality

- Removed duplicate `shaders/bio/batched_qs_ode_rk4_f64.wgsl` (Rust uses `shaders/numerical/`).
- Removed genuinely unused `read_buffer_u32()` from `searchsorted.rs` (duplicated by `WgpuDevice` API).
- Fixed 3 lifetime elision warnings in bio op wrappers (`BindGroupEntry<'_>`).
- Audited 36 `#[allow(dead_code)]` sites: 1 removed, 35 confirmed as legitimate reserves.

---

## [Unreleased] - February 21, 2026 (Session 31d — Cross-Spring Absorption)

### hotSpring Absorption

- **Staggered Dirac operator** — New `dirac_staggered_f64.wgsl` (122 lines) + `ops/lattice/dirac.rs`
  GPU pipeline. Kogut-Susskind staggered fermions with SU(3)×color multiplication, f64 precision,
  periodic boundaries. `DiracGpuLayout` for 4D lattice topology flattening. 5 CPU tests.

- **CG lattice kernels** — New `cg_kernels_f64.wgsl` (3 entry points) + `ops/lattice/cg.rs`.
  BLAS-like GPU kernels for Conjugate Gradient: `complex_dot_re`, `axpy`, `xpay`. Also exposed
  as standalone `WGSL_*_F64` constants for pipeline composition.

- **SubstrateCapability enum** — New capability-based dispatch model in `device/substrate.rs`:
  12 variants (F64Compute, F32Compute, QuantizedInference, BatchInference, WeightMutation,
  ScalarReduce, SparseSpMV, Eigensolve, ConjugateGradient, ShaderDispatch, SimdVector,
  TimestampQuery). Auto-probed from wgpu adapter features. NPU discovery via `/dev/akida*`.

### wetSpring Absorption

- **7 bio GPU op wrappers** — Full `WgpuDevice` compute pipeline structs:
  `HmmBatchForwardF64`, `AniBatchF64`, `SnpCallingF64`, `DnDsBatchF64`,
  `PangenomeClassifyGpu`, `QualityFilterGpu` (with `QualityConfig`), `Dada2EStepGpu`.
  Shared GPU helpers (`make_bgl`, `upload_uniform`, `submit`) via `snp.rs`.

- **ODE sweep shader** — New `batched_qs_ode_rk4_f64.wgsl` (120 lines): full-GPU RK4
  parameter sweep for QS/c-di-GMP ODE system (5 variables, 17 parameters per trajectory,
  Hill function kinetics, clamped integration).

### neuralSpring Confirmation

- Verified all neuralSpring absorption targets already present: Householder+QR eigensolver
  (`eigh_f64.rs`), 7 domain WGSL shaders, GPU PRNG (`xoshiro128ss`), CPU special functions
  (`erf`, `ln_gamma`), NVVM Ada Lovelace workaround.

---

## [Unreleased] - February 21, 2026 (Session 31c — Executor Wiring & Deep Refactoring)

### Executor Wiring

- **GpuExecutor::execute()** — Wired 16 additional MathOps: Log, Sin, Cos, Tan, Reciprocal,
  Square, Div, BatchMatMul, ReduceMax, ReduceMin, ReduceProd, Reshape, Transpose. All
  dispatched through existing Tensor API methods with WGSL shader backends. Consolidated
  binary ops (Add/Sub/Mul/Div) into a single match arm.

- **unified_hardware.rs CpuExecutor** — Eliminated `NotImplemented` stub by delegating to
  the standalone `cpu_executor::CpuExecutor` which already has full MathOp dispatch.

- **ProcessSpawner::load_wasm_with_verification** — Replaced empty-bytes placeholder with
  delegation to `BiomeExecutor::load_wasm_with_verification` (file loading + SHA256 checksum
  verification already implemented in `wasm_ops.rs`).

### Smart Refactoring

- **cache_hierarchy.rs** — Replaced 34-line verbose BGL layout with closure-based
  `bgl_entry(binding, read_only)` pattern. Collapsed duplicate warmup/timed dispatch loops
  into `run_pass` closure. Converted 23-line name-based substrate classification
  if/else-if chain to table-driven `NAME_TABLE` lookup.

- **esn_v2.rs** — 884→842 lines (-5%). Extracted `validate_config()` (5 validation checks
  consolidated into a single function with `check` closure) and `expect_size()` (reused for
  input, target, and prediction size validation across 4 call sites).

## [Unreleased] - February 21, 2026 (Session 31b — GPU Path Completion & Smart Refactoring)

### GPU Path Completion

- **MorseForceF64** — Wired 2-pass GPU shader dispatch (per-bond force computation +
  reduce-to-particle). CPU fallback for < 64 bonds. WGSL shader already existed with full
  Morse potential physics and Newton's third law force output.

- **BornMayerForceF64** — Wired N-body direct GPU shader dispatch. Each thread computes
  forces on one particle by iterating over all others within cutoff. CPU fallback for < 32
  particles. Geometric mixing rules (√(Ai·Aj), (ρi+ρj)/2) preserved.

### Implementation Completion

- **CpuExecutor::execute()** — Wired dispatch to `execute_unary_cpu`, `execute_binary_cpu`,
  `execute_reduce_cpu`, and `execute_matmul_cpu`. Removed `NotImplemented` stub. Added
  `read_f32` and `pack_f32` helpers for TensorStorage ↔ f32 conversion. Extended unary ops
  to cover Negate, Abs, Square, Sqrt, Reciprocal, Exp, Log, Sin, Cos, Tan.

- **Performance optimizer** — Implemented `get_recommendations()` analyzing runtime stats for
  low success rates, high memory, underutilization, and low efficiency. Implemented
  `update_model()` computing p95 execution times and baseline metrics per runtime.

### Smart Refactoring

- **lu_gpu.rs** — 780→302 lines (-61%). Extracted `make_bgl`, `make_pipe`, `make_bg`, and
  `dispatch` static helpers. Consolidated f32 path to share bind groups for steps 2-4 (was
  creating redundant separate groups). Both f32 and f64 paths now use identical helper pattern.

- **svd_gpu.rs** — 764→305 lines (-60%). Same helper extraction. Three different BGL patterns
  (5-binding main, 3-binding rotation, 3-binding Jacobi) now declared via `make_bgl` with
  buffer type slices instead of verbose per-entry structs. Jacobi sweep loop simplified.

## [Unreleased] - February 21, 2026 (Session 31 — Smart Refactoring & Unsafe Evolution)

### Smart Refactoring

- **qr_gpu.rs** — 933→486 lines (-48%). Extracted `dispatch` closure, `make_bgl` helper for
  declarative bind group layout creation, and `make_bg` helper for bind group construction.
  Eliminated 7 repeated encode→dispatch→submit blocks in the f64 Householder loop.

- **vfio.rs** — 915→802 lines (-12%). Extracted `write_iova_regs()`, `check_not_busy()`, and
  `poll_register()` helpers from `NpuBackend` trait methods. `load_model`, `load_reservoir`, and
  `infer` now share the same polling and MMIO write patterns.

- **probe.rs** — 831→571 lines (-31%). Extracted f64 throughput ratio probing into dedicated
  `probe_throughput.rs` (260 lines). Also extracted `dispatch` helper in the throughput probe's
  warmup/timed run loops. Shared `adapter_key()` and `lock_cache()` promoted to `pub(crate)`.

### Unsafe Evolution

- **buffer.rs** — Replaced `NonNull::new_unchecked(cpu_ptr)` with safe `NonNull::new().expect()`.
  The preceding assertions already guarantee non-null, making the unchecked variant unnecessary.

- **cpu.rs** — Replaced `Layout::from_size_align_unchecked()` in `AlignedBuffer::Drop` with
  safe `Layout::from_size_align().expect()`. Values are invariant from construction.

### Production Stub/Mock Evolution

- **Vulkan/OpenCL backends** — Renamed `new_stub()` to `new_uninitialized()` with proper docs
  explaining the constructor exists for capability reporting before device initialization.

- **Specialty runtime** — Removed misleading "mock/placeholder" comment from legitimate polling
  loop. Code correctly polls external legacy systems (mainframe/RTOS) that lack event channels.

### Hardcoding Evolution

- **Beardog endpoint** — Removed hardcoded `http://localhost:8000` fallback from
  `SongbirdNetworkConfigurator`. Now uses `BEARDOG_ENDPOINT` env → domain config → empty default.

## [Unreleased] - February 21, 2026 (Session 30 — metalForge Absorption & Deep Debt)

### Evolved

- **akida-driver capabilities** — Evolved `Capabilities` struct with 4 new metalForge-validated
  fields: `MeshTopology` (5×8×2 NP mesh enumeration), `ClockMode` (Performance/Economy/LowPower
  with measured penalties), `BatchCapabilities` (optimal batch=8, 2.35x speedup from PCIe
  amortization), and `WeightMutationSupport` (Full/ReadoutOnly/None). All discovered from sysfs
  at runtime — zero hardcoding.

- **ESN v2** — Added `predict_return_state()` for raw reservoir state access (essential for
  cross-substrate GPU→NPU pipeline validation) and `set_readout_weights()` for online readout
  switching (validated on AKD1000 via metalForge weight mutation discovery).

- **GPU f64 throughput ratio probe** — New `probe_f64_throughput_ratio()` in `device/probe.rs`
  measures actual f64:f32 performance ratio. metalForge discovered Titan V delivers 1:2 while
  RTX 4070 gives 1:64. Classification into `F64Tier` (Native/Capable/Consumer/Throttled)
  drives workload routing decisions.

- **NPU tolerance constants** — New `barracuda::npu::constants` module with hardware-validated
  values from metalForge deep probing: FC depth overhead (≤30%), batch speedup floor (≥1.5x),
  multi-output overhead (≤30%), weight mutation linearity (≤0.01), quantization error budgets
  (f32: 0.00001, int8: 0.05, int4: 0.30).

- **CLI mDNS discovery** — Evolved from stub returning empty Vec to complete implementation
  delegating to `toadstool::discovery::MdnsDiscoveryService` (uses mdns-sd, tokio-native).

- **Configurator stub removed** — Removed dead `_stub: String` field from
  `SongbirdNetworkConfigurator` (remnant from HTTP→Unix socket migration).

### Removed (dependency evolution)

- **which** — Removed from `akida-driver`. Replaced with pure Rust `find_in_path()` that
  searches `$PATH` using `std::env::split_paths` + `std::path::Path::is_file()`.

- **glob** — Removed from `akida-driver`. Replaced with shared `read_hwmon_power()` function
  using `std::fs::read_dir` to enumerate hwmon sysfs entries. Three backends (userspace, VFIO,
  kernel) now share the same helper instead of duplicating glob logic.

### Deep Debt Audit (Session 30)

- **Unsafe code**: All `unsafe` blocks have SAFETY comments — zero undocumented.
- **External deps**: All legacy deps (`once_cell`, `lazy_static`, `which`, `glob`, `tempdir`,
  `term_size`, `mdns`, `dashmap`) removed. 10 total external dep removals across S28-30.
- **Hardcoded paths**: `/etc/hostname` has env var fallback chain, `/etc/biomeos/discovery.json`
  has XDG-compliant 5-level cascade, `localhost` references only in test code or behind env vars.
- **Production mocks**: mDNS stub evolved. ESP32/Arduino are correct host-side implementations
  (not mocks). gRPC bail is properly loud (no silent failures).
- **Large files**: 33 files >500 lines identified; smart refactoring ongoing (5 files refactored
  in S28-29, probe.rs grew from metalForge absorption in S30).

## [Unreleased] - February 21, 2026 (Session 29 — Structural Refactoring & Dependency Evolution)

### Evolved

- **svd_gpu.rs** — Smart refactored from 973→842 lines by extracting `make_pipeline` closure
  (deduplicates 7 identical pipeline creation blocks) and `dispatch` closure (deduplicates 7
  identical encoder→pass→submit patterns in `execute_f64`). No behavioral change.

- **session/mod.rs** — Smart refactored from 968→569 lines by extracting op dispatch logic
  into `session/dispatch.rs` (420 lines). The `run()` match body, bind-group helpers, and
  uniform buffer creation moved to a separate `impl TensorSession` block. No behavioral change.

- **tensor/mod.rs** — Smart refactored from 948→799 lines by extracting scalar arithmetic
  and random generation methods into `tensor/ops.rs` (121 lines). Scalar ops compressed via
  shared `broadcast_scalar` helper. No behavioral change.

- **math_f64.wgsl** — Split from 1002→837 lines by extracting special functions (gamma, erf,
  bessel, encoding helpers) into `math_f64_special.wgsl` (175 lines). `math_f64_preamble()`
  concatenates both files at compile time. All 16 shader template tests pass.

- **gpu_executor.rs** — Replaced 3 production `try_into().unwrap()` calls with explicit
  array indexing (`[c[0]..c[7]]`), matching the pattern used by f32/i32/u32 arms.

- **Unsafe code evolution** — Improved SAFETY documentation on `Send`/`Sync` impls in
  `unified_memory/backends/cpu.rs` (AlignedBuffer) and `memory/pinned.rs` (PinnedMemory).
  Removed unused `PhantomData<Arc<()>>` field and `Arc` import from PinnedMemory.

- **Hardcoded paths evolved** — 2 more files updated:
  - `server/capabilities/mod.rs`: `/tmp` → `runtime_base_dir()` helper using `XDG_RUNTIME_DIR`
    then `std::env::temp_dir()`
  - `runtime/edge/src/lib.rs`: `/tmp/cache` → `std::env::temp_dir().join("toadstool-edge-cache")`

### Removed (dependency evolution)

- **once_cell** — Removed from workspace root and `toadstool-config`. All usage already
  migrated to `std::sync::LazyLock` (Rust 1.80+). Zero external-dep replacement.

- **lazy_static** — Removed from `security-policies`. Code already uses `std::sync::LazyLock`.

- **tempdir** — Removed from `toadstool-testing`. Deprecated crate; tests already use `tempfile`.

- **term_size** — Removed from `toadstool-cli`. Unused in source; terminal size available via
  `console` crate already in dependencies.

- **base64 0.21** — Unified all crates to base64 0.22. Removed unused base64 deps from
  `toadstool-client` and `nestgate`. CLI adapter wrappers already use the Engine API.

- **mdns** — Removed from workspace root and `runtime-edge`. Standardized on `mdns-sd` only.
  Edge `MDNSDiscovery` was a stub with no crate usage.

- **dashmap** — Removed from `distributed` and `runtime-gpu`. Both already evolved to
  `std::sync::RwLock<HashMap>` (consistent with barracuda pattern). Zero source usage.

- **which** — Removed from `toadstool-cli`. CLI uses `Command::new("which")` shell command,
  not the crate. Retained in `akida-driver` where it is actually used.

## [Unreleased] - February 21, 2026 (Session 28 — Deep Debt Evolution)

### Evolved

- **pipeline_cache.rs** — Replaced `expect("poisoned")` panics with `read_or_recover()` /
  `write_or_recover()` RwLock poison-recovery helpers. Caches safely recover from previously
  panicked threads (consistent with `probe.rs::lock_cache` pattern).

- **lu_gpu.rs** — Smart refactored from 996→854 lines by extracting `build_lu_pipeline()` helper
  that deduplicates 4 near-identical pipeline creation functions (find_pivot, row_swap,
  compute_multipliers, row_elimination). No behavioral change.

- **primal_discovery_complete.rs** — Hardcoded fallback ports `8080`/`8081`/`8082` extracted to
  named constants (`SONGBIRD_FALLBACK_PORT`, etc.) with cross-reference to
  `toadstool_config::ports::fallback`. Simplified env-var fallback chains.

- **Hardcoded paths evolved** — 4 files updated to prefer XDG/env-based paths:
  - `ipc_helpers/connection.rs`: `/tmp/biomeos-runtime` → `BIOMEOS_RUNTIME_DIR` + `std::env::temp_dir()`
  - `service_discovery/service.rs`: `/etc/biomeos/discovery.json` → `XDG_CONFIG_HOME` + `HOME/.config` fallback chain
  - `manual_jsonrpc/mod.rs`: `/etc/hostname` → `HOSTNAME` + `TOADSTOOL_GATE_ID` env vars first
  - `unibin/format.rs`: hardcoded `/tmp` → `std::env::temp_dir()`

- **gpu_executor.rs** — Extracted magic numbers (GPU memory/bandwidth/parallelism estimates)
  into `capability_defaults` module with named constants and documentation.

- **ML model placeholders evolved** — `vision.rs`, `whisper.rs`, `bert.rs` placeholder methods
  (`from_pretrained`, `detect`, `classify`, `transcribe`, `forward`) now return
  `Error::NotImplemented` instead of silently returning empty results. Tests updated to assert
  error behavior. Added `Debug` derives and `config()` accessor.

## [Unreleased] - February 21, 2026 (Session 27 — wetSpring/neuralSpring Full Shader Absorption)

### Added

- **16 new WGSL shaders** absorbed from wetSpring v5 and neuralSpring metalForge handoffs:

  **Bio/Genomics domain** (`shaders/bio/`, from wetSpring):
  - `ani_batch_f64.wgsl` — Batch pairwise Average Nucleotide Identity (ANI)
  - `snp_calling_f64.wgsl` — Position-parallel SNP calling with allele frequency
  - `dnds_batch_f64.wgsl` — Batch pairwise dN/dS (Nei-Gojobori 1986) with Jukes-Cantor correction
  - `pangenome_classify.wgsl` — Pangenome gene classification (core/accessory/unique/absent)
  - `hmm_forward_f64.wgsl` — HMM batch forward algorithm (f64, log-domain)
  - `dada2_e_step.wgsl` — DADA2 E-step log-probability computation
  - `quality_filter.wgsl` — Per-read parallel FASTQ quality trimming
  - `locus_variance.wgsl` — Per-locus allele frequency variance for FST (from neuralSpring)

  **ML/Evolution domain** (`shaders/ml/`, mixed provenance):
  - `rf_batch_inference.wgsl` — Batch Random Forest inference with SoA tree layout (wetSpring)
  - `hmm_forward_log.wgsl` — HMM forward pass, f32 log-domain single-step (neuralSpring)
  - `batch_fitness_eval.wgsl` — Batch fitness evaluation for evolutionary algorithms (neuralSpring)

  **Numerical** (`shaders/numerical/`):
  - `rk4_parallel.wgsl` — Parallel multi-system RK4 for Hill-function ODEs, f32 (neuralSpring)

  **Math/Distance** (`shaders/math/`):
  - `pairwise_jaccard.wgsl` — Pairwise Jaccard distance for PA matrices (neuralSpring)
  - `pairwise_hamming.wgsl` — Pairwise Hamming distance for sequence comparison (neuralSpring)
  - `spatial_payoff.wgsl` — Spatial prisoner's dilemma payoff stencil (neuralSpring)

  **Reduce** (`shaders/reduce/`):
  - `mean_reduce.wgsl` — Single-workgroup arithmetic mean reduction, f32 (neuralSpring)

  **Spectral** (`shaders/spectral/`):
  - `batch_ipr.wgsl` — Batch inverse participation ratio for localization analysis (neuralSpring)

- **Householder+QR eigensolver** (`ops/linalg/eigh_f64.rs`) — CPU f64 eigensolver absorbed from
  neuralSpring (S-12 resolution). Achieves LAPACK-level accuracy (~1e-14) at all matrix sizes,
  replacing Jacobi iteration for f64 workloads. 9 unit tests (2x2 through 32x32, orthogonality).

### Fixed

- **NVVM Ada Lovelace f64 transcendentals bug** — `GpuDriverProfile::detect_workarounds()` now
  adds `NvvmAdaF64Transcendentals` workaround for NVIDIA proprietary driver on Ada Lovelace (SM89).
  `WgpuDevice::needs_f64_exp_log_workaround()` returns `true` for RTX 4070/4080/4090.
  Added `needs_pow_f64_workaround()` and `is_nvidia_ada_lovelace()` detection methods.
  Discovered by wetSpring on RTX 4070 (Feb 2026).

### Notes

- `batched_qs_ode_rk4_f64.wgsl` (wetSpring) was already absorbed in a prior session
- `head_split.wgsl`, `head_concat.wgsl`, `xoshiro128ss.wgsl` (neuralSpring) already present
- QS ODE RK4 f64, Smith-Waterman, Gillespie SSA, Felsenstein, Tree Inference, GEMM f64,
  LogSumExp, RK4/45, PRNG already absorbed from prior wetSpring/neuralSpring handoffs
- See `ecoPrimals/wetSpring/HANDOFF_WETSPRING_TO_TOADSTOOL_FEB_20_2026.md`
- See `ecoPrimals/neuralSpring/wateringHole/handoffs/NEURALSPRING_TOADSTOOL_HANDOFF_FEB21_2026.md`

---

## [Unreleased] - February 21, 2026 (Session 26 — hotSpring v0.6.0 Shader Math Absorption)

### Added

- **Spectral theory module** (`barracuda/src/spectral/`) — Absorbed from hotSpring v0.6.0 (commit 6bd0047):
  - `lanczos.rs` — Lanczos tridiagonalization with full reorthogonalization for sparse symmetric eigensolve
  - `tridiag.rs` — Sturm bisection eigensolve for symmetric tridiagonal matrices
  - `anderson.rs` — Anderson localization models (1D/2D/3D), Lyapunov exponent computation
  - `hofstadter.rs` — Almost-Mathieu operator, Hofstadter butterfly (spectral topology)
  - `stats.rs` — Level spacing ratio (Poisson vs GOE), band detection
  - `sparse.rs` — `SpectralCsrMatrix` with GPU `WGSL_SPMV_CSR_F64` shader
  - 19 unit tests covering Lanczos/Sturm parity, Lyapunov exponent, spectrum bounds
- **ESN WGSL shaders** (`barracuda/src/shaders/ml/`) — Absorbed from hotSpring v0.6.0:
  - `esn_reservoir_update.wgsl` — Fused W_in*input + W_res*state → leaky tanh
  - `esn_readout.wgsl` — Readout matrix-vector product for reservoir computing
- **Provenance**: hotSpring v0.6.0 (Kachkovskiy spectral theory, 18 papers, 454 tests, 33/33 validation suites)

### Notes

- Already absorbed in prior sessions: `complex_f64.wgsl`, `su3.wgsl`, `wilson_plaquette_f64.wgsl`,
  `su3_hmc_force_f64.wgsl`, `higgs_u1_hmc_f64.wgsl`, CellListGpu fix, GPU FFT f64
- Nuclear HFB shaders remain in hotSpring (domain-specific, downstream consumer)
- See `ecoPrimals/hotSpring/wateringHole/handoffs/HOTSPRING_V060_CONSOLIDATED_HANDOFF_FEB21_2026.md`

---

## [Unreleased] - February 21, 2026 (Session 25 — Unit Test Coverage Expansion)

### Added

- **172 new unit tests** across 11 core modules to improve coverage toward 90% target:
  - `toadstool-common/service_discovery/endpoint.rs` (13 tests) — URL parsing scenarios
  - `barracuda/ops/expand/compute.rs` (19 tests) — broadcast shape, strides
  - `barracuda/dispatch/config.rs` (14 tests) — dispatch thresholds, GPU routing
  - `barracuda/workload.rs` (27 tests) — workload classification, sparsity, device selection
  - `barracuda/resource_quota.rs` (22 tests) — quota tracking, VRAM limits
  - `barracuda/numerical/rk45.rs` (16 tests) — ODE solver config, error paths
  - `toadstool/composition_constraints/constraint.rs` (8 tests) — hard/soft classification
  - `toadstool/composition_constraints/evaluation.rs` (8 tests) — satisfaction scoring
  - `toadstool/composition_constraints/request.rs` (13 tests) — composition requests
  - `toadstool/universal/types.rs` (16 tests) — `SecurityLevel`, `PrimalType`, `NetworkLocation`
  - `toadstool/execution.rs` (16 tests) — `ExecutionStatus`, `RuntimeType`, inputs/outputs
- **`Rk45Config::with_max_steps(usize)`** — builder method for maximum integration steps
- **`Rk45Config::with_safety(f64)`** — builder method for step size safety factor

### Fixed

- **`ipc/server.rs`** — removed unused `PathBuf` import warning
- **`runtime.rs` test** — case-insensitive error message matching for "Not found" variants

---

## [Unreleased] - February 20, 2026 (Sessions 19–24 — Debt Sprint + Test Graduation + ML Ops)

### Added

- **`TensorSession` ML ops** (`session.rs`) — `matmul`, `relu`, `gelu`, `softmax`, `layer_norm`,
  `reshape`, `head_split`, `attention`, `head_concat`. Covers all 11 neuralSpring handoff items.
  All ops encode in one `CommandEncoder` / `queue.submit()`. 6 new fused MLP/transformer tests.
- **`GemmCachedF64`** (`ops/linalg/gemm_f64.rs`) — pre-compiled pipeline + GPU-resident weight matrix B.
  `multiply(a)` only uploads A; B stays on GPU. 60× speedup for repeated-B workloads (taxonomy).
  `GemmF64::WGSL` published as `pub const` — removes wetSpring's fragile `include_str!` path.
- **`crates/barracuda/src/device/driver_profile.rs`** — extracted from `capabilities.rs` (D-S17-002):
  `GpuDriverProfile`, `DriverKind`, `CompilerKind`, `GpuArch`, `Fp64Rate`, `Workaround`, `EigensolveStrategy`.
  Re-exported via `capabilities.rs`; zero caller changes required.
- **`apply_l1_offsets`** WGSL entry point (`prefix_sum.wgsl`) — two-level prefix scan up to 16M elements.
  `ParallelFilter::execute()` auto-selects 4-pass (≤ 65 K) or 6-pass (≤ 16 M) path (D-S16-003).
- **`crates/integration-tests/tests/chaos/fault_injection.rs`** (10 tests) — `ChaosScenario` fault injection.
- **`crates/integration-tests/tests/chaos/resilience_tests.rs`** (9 tests) — fault recovery + system state.
- **`crates/integration-tests/tests/security/penetration_tests.rs`** (13 tests) — `SecurityContext` boundary enforcement.
- **`error_paths_discovery_tests.rs`** graduated to `tests/` (10 tests, rewritten for real API).

### Changed

- **`capabilities.rs`** (929 → 505 lines) — hardware limits + wgpu dispatch only; driver types moved to `driver_profile.rs`.
- **`capabilities.rs::classify_substrate()`** — vendor-ID-first classification
  (VENDOR_NVIDIA/AMD/INTEL/APPLE/ARM/QUALCOMM); string-name fallback for zero-vendor-ID Mesa adapters.
- **`ParallelFilter::execute()`** — `n > 16M` now returns `BarracudaError::InvalidInput` instead of silently wrapping.

### Fixed

- **`wetSpring/barracuda/Cargo.toml`** — `path = "../../phase1/toadstool/crates/barracuda"` →
  `path = "../../phase1/toadStool/crates/barracuda"` (Linux case-sensitive filesystem fix).
- **`wetSpring/barracuda/src/bio/gemm_cached.rs`** — `include_str!("../../../../phase1/toadstool/...")` →
  `barracuda::ops::linalg::GemmF64::WGSL` (removes cross-repo source path dependency).
- **`fault_tests.rs`** / **`security_tests.rs`** graduated — `FaultType` field names corrected
  (`node_id`, `consumption_percent`, `loss_rate`, `duration_ms`); `IsolationLevel::Enhanced` (not `Strict`);
  empty-caps validation returns `Err`.

### Removed

- 8 stale duplicate test files from `crates/integration-tests/tests/pending/` (already graduated in S16–S23).

---

## [Unreleased] - February 20, 2026 (Session 18 — Phase 3 Live + Apple GPU + Zero-Copy + Integration Tests)

### Added

- **`Tensor::from_arc_buffer(Arc<wgpu::Buffer>, shape, device)`** — zero-copy Tensor construction
  from an existing shared buffer. Eliminates the GPU→CPU→GPU round-trip when bridge code wraps
  a `wgpu::Buffer` back into a Tensor (D-S16-001 resolution).
- **`Tensor::try_arc_buffer() -> Option<Arc<wgpu::Buffer>>`** — returns the inner Arc for
  Owned buffers; used by `GpuTensorStorage::from_tensor()` to detect the fast path.
- **`GpuArch::AppleM`** — Apple M-series GPU architecture variant in `capabilities.rs`.
  Detected from adapter names `"apple m"` / `"apple paravirtual"`.
- **`AppleMLatencyModel`** (`device/latency.rs`) — software-emulated f64 FMA ~16 cy, f32 ~4 cy.
  `model_for_arch(GpuArch::AppleM)` returns this model.
- **`crates/integration-tests/`** — Workspace integration test crate (D-S16-004).
  3 active suites: `chaos_engineering_scenarios`, `error_paths_config_tests`,
  `pure_rust_validation_tests` (13 pass, 7 ignored). 12 pending suites in `tests/pending/`
  with `README.md` tracking table.

### Changed

- **`WgpuDevice::compile_shader_f64()`** — Phase 3 `WgslOptimizer` wired into the compilation
  hot path. Pipeline: `ShaderTemplate::for_driver_auto()` → `WgslOptimizer::optimize()`.
  Fast-path guard: optimizer is a no-op when `@ilp_region` / `@unroll_hint` annotations are
  absent (zero overhead on shaders without annotations). Latency model from
  `GpuDriverProfile::latency_model()` (SM70=8cy, RDNA2=4cy, AppleM=16cy, else Conservative).
- **`GpuTensorStorage.buffer`** changed from `wgpu::Buffer` to `Arc<wgpu::Buffer>`.
  `from_tensor()` selects zero-copy (`Arc::clone`) for Owned tensors or GPU-to-GPU copy
  (`copy_buffer_to_buffer`) for pooled tensors — no CPU involvement in either path.
- **`GpuExecutor::execute()`** — output wrapping now uses `GpuTensorStorage::from_tensor()`;
  the old `to_vec()` + `write_from_cpu()` round-trip is removed.
- **`detect_fp64_rate(GpuArch::AppleM)`** returns `Fp64Rate::Software` (no native f64 silicon).
- Workspace root `tests/` cleared of all bare `.rs` files (migrated to `crates/integration-tests/`).

### Fixed

- Cross-vendor latency matrix now complete: SM70–SM89 (Sm70Model), RDNA2/3/CDNA2 (Rdna2Model),
  Apple M (AppleMLatencyModel), Intel/Unknown (ConservativeModel). No GPU family falls through
  to an incorrect model.
- `model_for_arch()` exhaustive match — `GpuArch::AppleM` and `GpuArch::IntelArc` now have
  dedicated arms instead of sharing a wildcard fallback.

---

## [Unreleased] - February 19, 2026 (hotSpring → ToadStool Absorption)

### NAK-Optimized Eigensolve Shader

#### Added
- **`shaders/linalg/batched_eigh_nak_optimized_f64.wgsl`** — drop-in replacement for
  `batched_eigh_single_dispatch_f64.wgsl` with 5 NAK compiler workarounds:
  identical bind group layout and entry point, no Rust changes required.
  Validated: 2–4× speedup on NVK (Mesa nouveau), neutral on proprietary drivers,
  eigenvalues ≡ CPU reference to 1e-3 relative, NAK-optimized ≡ baseline to 1e-15.

### StatefulPipeline (Iterative Simulation Pattern)

#### Added
- **`staging/stateful.rs`**: `StatefulPipeline`, `KernelDispatch`, `StatefulConfig` —
  companion to `UnidirectionalPipeline` for MD/HFB/PDE workloads where state stays
  GPU-resident and only a scalar (KE, PE, temperature) crosses back per iteration.
  `run_iterations(chain, buf, n)` encodes N dispatches in one GPU submit, reads back
  exactly `convergence_scalars × 8` bytes via persistent staging buffer.
  `run_until_converged()` provides tolerance-based stopping with configurable readback cadence.
- Exported from `staging::` alongside `UnidirectionalPipeline`.

### ReduceScalarPipeline (GPU Sum-Reduction First-Class Primitive)

#### Added
- **`pipeline/reduce.rs`**: `ReduceScalarPipeline` — two-pass `sum_reduce_f64` /
  `max_reduce_f64` / `min_reduce_f64` returning a single f64 scalar (8 bytes readback).
  Eliminates 12+ lines of bind-group boilerplate per use site.
  `scalar_buffer()` returns the GPU-side result for zero-readback pipeline chaining.
  At N=10,000 this reduces energy readback from 80,000 bytes to 8 bytes per dump (10,000×).
- Exported from `pipeline::` as `ReduceScalarPipeline`.

### GPU-Resident Cell-List Construction

#### Added
- **`shaders/misc/atomic_cell_bin.wgsl`** — pass 1: one thread per particle,
  `atomicAdd` to count particles per cell; outputs `cell_ids[N]`.
- **`shaders/misc/cell_list_scatter.wgsl`** — pass 3: scatter particle indices
  into `sorted_indices[N]` using `cell_start[Nc]` prefix-sum offsets;
  uses `atomicAdd` on per-cell write cursors for conflict-free concurrent scatter.
- **`ops/md/neighbor/cell_list_gpu.rs`**: `CellListGpu` — Rust orchestrator:
  allocates all GPU buffers once, encodes 3-pass build (bin + prefix-sum + scatter)
  into a single `queue.submit()`. Exposes `sorted_indices()`, `cell_start()`,
  `cell_count()` as GPU buffer references for direct force-kernel binding.
  No CPU readback during rebuild. Eliminates 240 KB readback + 240 KB re-upload
  every 20 MD steps at N=10,000.
- Exported from `ops::md` as `CellListGpu` alongside existing `CellList`.

### NAK Deficiency Documentation

#### Added
- **`contrib/mesa-nak/NAK_DEFICIENCIES.md`** — formal decomposition of the 5 NAK
  compiler deficiencies responsible for the 149× NVK vs proprietary gap on SM70
  f64 loop-heavy kernels: loop unrolling (~4×), register allocation (~2×),
  instruction scheduling (~1.5×), FMA fusion (~1.3×), branch predicates (~1.1×).
  Includes Mesa Rust patch locations, proposed fixes, validation strategy,
  contribution priority table, and cross-references to WGSL workarounds.

---

## [Unreleased] - February 19, 2026 (Sessions 9–11)

### Zero-Copy Binary Payloads

#### Changed
- **`WorkloadSubmission.data`**, **`WorkloadResult.data`**: `Vec<u8>` → `bytes::Bytes`
- **`ExecutionInput.data`**, **`ExecutionOutput.data`**: `Vec<u8>` → `bytes::Bytes`
- **`ExecutableSource::Bytes { data }`**, **`WasmModuleSource::Bytes { data }`**: `Vec<u8>` → `bytes::Bytes`
- **`TarpcWorkloadSubmission.payload`**: `Vec<u8>` → `bytes::Bytes`
- All `.clone()` calls on hot binary payloads now O(1) refcount bumps

#### Added
- `bytes = "1"` workspace dependency; added to `core/toadstool`, `server`, `testing`, `runtime/native`, `runtime/wasm`, `distributed`

### Sleep Elimination (27 calls)

#### Changed
- **`circuit_breaker.rs`**, **`metrics_middleware.rs`**: `std::time::Instant` → `tokio::time::Instant`; tests use `#[tokio::test(start_paused = true)]` + `advance()`
- **`memory/tracker.rs`**: `AllocationInfo.allocated_at` → `tokio::time::Instant`; `test_memory_leak_detection` uses `advance()`
- **`performance/manager.rs`**: per-iteration timing uses `tokio::time::Instant::now()`; benchmark tests use `advance()`
- **`performance_hardening/async_ops.rs`**: `test_async_batcher_queue_full` uses `tokio::sync::Barrier` + `timeout` — eliminates 5ms ordering sleep
- **`primal_discovery_complete.rs`**: `test_cache_stats_stale_entries` sets `cache_ttl: Duration::ZERO` — no sleep needed
- **`capability_provider.rs`**: removed 50ms sleep after socket bind (bind is synchronous)
- **`integration/helpers.rs`**: removed all 5 artificial duration sleeps from simulation helpers
- **`multi_device_integration.rs`**: removed 3 GPU hold/cleanup sleeps (`DeviceLease::drop()` is atomic)
- **`coordinator_executor.rs`**: replaced `sleep(50ms)` with `tokio::spawn` + `Notify` + `AtomicBool` fan-out

#### Removed
- All `tokio::time::sleep` calls from test code except chaos tests

### Hardcoding Eliminated

#### Changed
- **`sandbox/src/types.rs`**: removed hardcoded `["8.8.8.8", "1.1.1.1"]` DNS servers; default is empty (inherits from host)
- **`DnsConfig`**: derives `Default` (empty, host-inherited)
- **`ollama.rs`**: reads `$OLLAMA_HOST` or discovers via Songbird capability (no hardcoded `127.0.0.1`)
- **`TelemetryConfig.enabled`**: `true` → `false` (opt-in telemetry)

#### Added
- `system_dns_resolvers()` helper in `configurator/core.rs` — reads system resolver for discovery DNS

### Code Structure

#### Changed
- **`crates/server/src/pure_jsonrpc.rs`** (979 lines) → **`crates/server/src/pure_jsonrpc/`** module:
  - `types.rs` — request/response types and traits
  - `handler.rs` — `JsonRpcHandler` with `SemanticMethodRegistry` wired
  - `mod.rs` — public API
  - `tests.rs` — integration tests
- **`biomeos_integration/storage_backend/mod.rs`** (987 lines) → 4 focused files:
  - `mod.rs` (64 lines) — `StorageBackend` trait + `VolumeStatus` enum
  - `nestgate.rs` (306 lines) — `NestGateBackend`
  - `inmemory.rs` (210 lines) — `InMemoryBackend`
  - `tests.rs` (68 lines) — shared backend test suite

#### Added
- `SemanticMethodRegistry` wired into `JsonRpcHandler::handle_method()` — semantic routes resolve before dispatch

### Bug Fixes

#### Fixed
- **`UnifiedBuffer::drop()`**: `metrics.total_allocated` now decremented (was only updating the outer `AtomicUsize`); both fields updated in single `RwLock` write
- **`DualChipEnsemble::get_ensemble_state()`**: sequential device queries → `rayon::join` parallel execution

### CLI Executor Coverage

#### Added
- 15 inline `#[cfg(test)]` tests across `executor/display.rs` (6), `executor/signals.rs` (4), `executor/resources.rs` (5)
- `test_send_signal_to_dead_process_returns_err` — reliable dead-PID test via spawn+wait

### Coverage

#### Changed
- Line coverage (non-GPU): **61.35% → 63.02%** (+1.67 pp)
- Function coverage (non-GPU): **66.47% → 68.58%** (+2.11 pp)
- `cargo llvm-cov` workspace run: SIGSEGV resolved — exits 0 consistently

---

## [Unreleased] - February 19, 2026 (Sessions 4–8)

### Sovereign Compute — Phases 0–3 Complete

#### Added
- **`crates/barracuda/src/device/latency.rs`** (Phase 2): `LatencyModel` trait, `WgslOpClass` enum,
  `Sm70LatencyModel` (DFMA=8cy, based on arXiv:1804.06826), `Rdna2LatencyModel` (VFMA64≈4cy),
  `ConservativeModel` (unknown GPU fallback), `MeasuredModel` (from bench_f64_builtins probe).
  `model_for_arch(GpuArch)` dispatch. 7 unit tests.
- **`GpuDriverProfile::latency_model()`** (`capabilities.rs`): returns arch-specific `LatencyModel`.
- **`crates/barracuda/src/shaders/optimizer/mod.rs`** (Phase 3): `WgslOptimizer` struct,
  `new()`, `for_arch()`, `Default` (ConservativeModel), `optimize()` orchestrator, `reorder_ilp_regions()`.
- **`crates/barracuda/src/shaders/optimizer/dependency_graph.rs`**: `WgslDependencyGraph::parse()`
  builds a let-binding DAG from `@ilp_region` blocks; `classify_op()` heuristic for high-latency ops.
- **`crates/barracuda/src/shaders/optimizer/ilp_reorderer.rs`**: `IlpReorderer::reorder()` —
  ASAP list scheduling via `BinaryHeap<Schedulable>`, release_cycle propagation.
- **`crates/barracuda/src/shaders/optimizer/loop_unroller.rs`**: `WgslLoopUnroller::unroll()` —
  processes `// @unroll_hint N` annotations, word-boundary-safe variable substitution, max 32 iters.
- **`ShaderTemplate::for_driver_auto()`** wired: fossil substitution → transcendental workaround →
  `WgslOptimizer::default().optimize()`. All compiled shaders pass through the optimizer.
- **`ShaderTemplate::for_driver_profile()`**: hardware-accurate variant using `GpuDriverProfile::latency_model()`.
- **`contrib/mesa-nak/sm70_instr_latencies.rs`**: Mesa NVK MR patch — SM70–SM89 DFMA=8cy match arm.
- **`contrib/mesa-nak/rdna2_instr_latencies.rs`**: Mesa ACO/RADV MR patch — RDNA2/3 VFMA64=4cy.

### Audit Wave — F-001 through F-009

#### Fixed
- **F-001**: Universal scheduler test compilation failures (primal routing dead-code wired in 5 tests).
- **F-003**: `workload_migration/validation.rs` rewritten — `ResourceRequirements` derives from
  `WorkloadSpec`, `PreflightOutcome` enum, `validate_preflight()` with sysinfo CPU/memory check,
  `PreMigrationSnapshot::capture()` / `rollback()`. 11 unit tests.
- **F-004**: `StorageProvisioningConfig` hardcoded endpoint deprecated; `Default` impl added.
- **F-005**: `SoftwareHsmProvider` (AES-256-GCM + ed25519-dalek) and `LocalKeyringProvider`
  (D-Bus Secret Service probe + software fallback) implemented. Display input full Linux keymap
  (nav keys, F1–F12, A–Z, 0–9). Window focus via `Arc<RwLock<Option<WindowId>>>` threading across
  async tasks; `WindowUnfocused` event bug fixed (was reading stale focus before overwrite).
- **F-007**: `compute.*` vs `toadstool.*` namespace contract documented in `docs/reference/SERVER_METHODS.md`.
- **F-009**: Phases 1–3 complete (see above).

#### Added
- **`LoadBalancer`**: Equal (round-robin), Weighted, Dynamic (least-loaded with health decay). 6 tests.
- **RISC-V `V` extension detection** in `cpu_resource.rs` and `auto_config/hardware/cpu.rs`.
- **`llvm-cov` baseline**: 61.35% line coverage across non-GPU crates.

---

## [Unreleased] - February 18, 2026

### biomeOS Node Atomic Alignment
- Added `resources.*` method aliases (`resources.estimate`, `resources.validate_availability`, `resources.suggest_optimizations`) — biomeOS neural API routes `compute.estimate` → `resources.estimate` before calling our socket
- Added `ai.local_inference` and `ai.local_execute` aliases routing to resource estimation handlers
- Added `compute.health`, `compute.version`, `compute.capabilities` biomeOS aliases
- Updated Songbird `ipc.register` capability list to include biomeOS Node Atomic set: `["compute","workload","orchestration","ai_local","gpu","wasm","container"]`
- Socket endpoint now auto-derives XDG-compliant path: `$XDG_RUNTIME_DIR/biomeos/toadstool.sock`

### Deep Debt Wave 3 (Feb 18)
- Smart-refactored 10 files: `batched_eigh_gpu`, `wgpu_device`, `tensor_context`, `workload_migration`, `deployment_layer`, `songbird/types`, `workload/analyzer`, test files (`three_springs`, `hotspring`, `capabilities/tests`)
- D-002: Hardcoded timeouts replaced with `toadstool_common::constants::timeouts` throughout
- D-004: Stale docs updated (cudarc 0.11→0.19, WebSocket refs removed)

### Deep Debt Wave 4 (Feb 18)
- Smart-refactored: `sparsity` (1242L), `fd_gradient_f64` (1175L), `manual_jsonrpc` (1100L)
- D-001 partial: `device/test_pool.rs` shared GPU device foundation + 9 ops modules migrated

### Deep Debt Wave 5 (Feb 18) — D-003 RESOLVED
- **ALL non-showcase files now ≤ 1000 lines**
- Split: `cg_gpu`, `pppm_gpu`, `precision`, `primal_sockets`, `service_discovery`, `cuda_impl`, `ipc_helpers`, `composition_constraints`, `biomeos/auth`, `unibin`, `resource_optimizer`
- Fixed collapsible-if and is_multiple_of clippy warnings
- Zero clippy warnings across entire workspace

---

### [2026-02-17] - cudarc 0.19 Upgrade + Clippy Cleanup

**Impact**: CUDA backend modernized with real device queries; workspace clippy-clean.

#### Changed

- **cudarc 0.11 → 0.19 Upgrade** (`crates/runtime/gpu/src/backends/cuda_impl.rs`):
  - `CudaDevice` → `CudaContext` (Arc-wrapped for Clone)
  - Device name: hardcoded → `ctx.name()`
  - Compute capability: hardcoded (7, 5) → `ctx.compute_capability()`
  - Memory allocation: `device.htod_copy()` → `stream.clone_htod()`
  - Kernel launch: `func.launch()` → `stream.launch_builder(&func).arg(...).launch(cfg)`
  - Module loading: `device.load_ptx()` → `context.load_module(Ptx::from_src())`
  - `FrameworkHandle::Cuda` now holds `Arc<CudaContext>` (cloneable)

- **Clippy Cleanup** (44 warnings resolved):
  - barracuda: 43 auto-fixes (div_ceil, is_multiple_of, slice calculations)
  - barracuda: 1 manual fix (CellSortResult type alias for complex return type)
  - toadstool-server: 1 auto-fix (map iteration pattern)

#### Added

- **CellSortResult Type Alias** (`crates/barracuda/src/ops/md/forces/yukawa_celllist_f64.rs`):
  ```rust
  pub type CellSortResult = (Vec<f64>, Vec<usize>, Vec<u32>, Vec<u32>);
  ```

#### Updated

- `crates/runtime/gpu/Cargo.toml` — cudarc 0.11 → 0.19
- `showcase/cross-platform/Cargo.toml` — cudarc 0.11 → 0.19
- `DEEP_DEBT_STATUS.md` — cudarc upgrade documented

#### Notes

- WebGPU tests may fail in parallel due to resource exhaustion (too many concurrent device connections). Use `--test-threads=1` if needed.
- Intentional deprecation warnings remain for `BEARDOG`/`NESTGATE` migration helpers.

---

### [2026-02-16] - Three Springs Validation + Bug Fixes + Deep Debt Evolution

**Impact**: Three validation projects (313+ checks); three critical bug fixes; ecoBin v2.0 compliance.

#### wetSpring Bray-Curtis Shader Absorbed

The `bray_curtis_pairs_f64.wgsl` shader from wetSpring has been absorbed into ToadStool:

- **Shader**: `shaders/math/bray_curtis_f64.wgsl`
- **Orchestrator**: `ops::bray_curtis_f64::BrayCurtisF64`
- **API**: `condensed_distance_matrix(samples, n_samples, n_features)`
- **Tests**: 5 unit tests (CPU reference, indexing, known values)

This is a general-purpose distance metric used for:
- Metagenomics diversity analysis (species abundance profiles)
- Ecological community comparison
- Any non-negative abundance/count data comparison

#### hotSpring v0.5.5 Quality Handoff Acknowledged

The hotSpring team completed a code quality hardening pass:
- 182 unit tests (up from 158)
- 39% line coverage (up from 33%)
- 8 WGSL shaders extracted from inline code
- Zero inline magic numbers (all tolerances centralized)
- Identified 3 ToadStool primitives for next evolution:
  - `SumReduceF64` — Ready for HFB energy integrands
  - `SpinOrbitGpu` — Ready for HFB Hamiltonian
  - `FusedMapReduceF64` — Fixed (TS-004) for MD observables

#### airSpring ToadStool Issues Resolution (TS-001 through TS-004)

All four ToadStool issues identified by the airSpring team have been resolved:

- **TS-001 (Critical)**: `pow_f64` in `batched_elementwise_f64.wgsl` now handles fractional exponents
  - Previously returned 0.0 for non-integer exponents (blocked FAO-56 Eq. 7: exponent 5.26)
  - Now uses `exp(exp * log(base))` for proper fractional power computation
  - Integer exponents still use fast binary exponentiation

- **TS-002 (Medium)**: Created Rust orchestrator `batched_elementwise_f64.rs`
  - `BatchedElementwiseF64` executor for FAO-56 ET₀ and water balance operations
  - Convenience methods: `fao56_et0_batch()`, `water_balance_batch()`
  - Type aliases: `StationDayInput`, `WaterBalanceInput`
  - CPU fallback for small batches (<64 elements)
  - CPU reference implementations for validation

- **TS-003 (Medium)**: Fixed `acos`/`sin` precision drift in f64 WGSL shaders
  - `sin_simple()`: Extended Taylor series (13 terms, ~1e-15 precision)
  - `cos_simple()`: Full Taylor series (12 terms)
  - `acos_simple()`: New algorithm using `asin_core()` for |x| > 0.5
  - `asin_core()`: Padé approximation for |x| <= 0.5

- **TS-004 (High)**: Fixed `FusedMapReduceF64` buffer conflict for N>=1024
  - `reduce_partials_pass()` now uses separate input/output buffers
  - Previously bound same buffer to both bindings (race condition)
  - Returns new output buffer instead of modifying in place

#### Health Check & Capabilities Query Evolution (Continued)

- **`health_check()` method evolved** (`beardog_integration/client.rs`):
  - Now probes endpoints via `beardog.health` RPC call
  - Updates `healthy` and `latency_ms` based on actual response
  - Previously just returned discovered endpoints without probing

- **`query_capabilities_async()` added** (`beardog_integration/client.rs`):
  - Runtime capability discovery via `beardog.capabilities` RPC
  - Returns actual algorithms, security level, and hardware status
  - Works around CryptoProvider trait lifetime constraint

#### Validation Projects

- **hotSpring** (nuclear physics): 195/195 checks — HFB, MD, eigensolve, BCS
- **wetSpring** (life science): 48/48 checks — Shannon, Simpson, Bray-Curtis
- **airSpring** (precision agriculture): 70/70 Rust + 142 Python — FAO-56 ET₀, soil, water balance

#### math_f64.wgsl Precision Evolution

All transcendental functions now use the `(zero + literal)` pattern for full f64 precision:

- **exp_f64()**: Updated coefficients and 2^k scaling (O(log k) vs O(k) before)
- **sin_f64()**, **cos_f64()**: Full precision Taylor coefficients, added c15 term
- **sinh_f64()**, **cosh_f64()**: Updated to use precision pattern
- **erf_f64()**: Abramowitz & Stegun with full precision constants
- **gamma_f64()**, **lanczos_core_f64()**: Lanczos coefficients at full f64
- **bessel_j0_f64()**: Polynomial coefficients at full f64

This addresses wetSpring Priority 3 (`exp_f64` in math_f64.wgsl) and ensures all
NVVM-rejected builtins (log, exp, pow, sin, cos) have ~1e-15 precision implementations.

#### New Shaders

- **cosine_similarity_f64.wgsl**: f64 cosine similarity for MS2 spectral matching (wetSpring Priority 2)
  - Matrix mode: N×M all-pairs similarity
  - Single-pair mode: workgroup reduction for efficient single comparison
  - Uses (zero + literal) pattern throughout

- **fused_map_reduce_f64.wgsl**: Unified single-dispatch map+reduce (wetSpring Priority 1)
  - MapOp: Identity, Shannon, Simpson, Square, Abs, Log, Negate
  - ReduceOp: Sum, Max, Min, Product
  - Convenience methods: `shannon_entropy()`, `simpson_index()`, `sum_of_squares()`
  - Smart CPU/GPU routing: CPU fallback for n < 1024

- **batched_elementwise_f64.wgsl**: Unified batched computation template (airSpring)
  - FAO-56 Penman-Monteith ET₀ (full implementation)
  - Water balance daily update
  - One workgroup per batch element pattern

- **kriging_f64.wgsl + KrigingF64**: Spatial interpolation (airSpring + wetSpring)
  - Ordinary Kriging with 4 variogram models (Spherical, Exponential, Gaussian, Linear)
  - Kriging variance (uncertainty estimation)
  - Simple Kriging variant for known mean
  - Empirical variogram fitting via method of moments

### Test Suite: `three_springs_evolution_tests.rs`

Comprehensive testing for all three springs evolution primitives:

- **Unit Tests (19)**: Shannon entropy, Simpson index, variograms, kriging interpolation
- **E2E Tests (3)**: Biodiversity pipeline, soil moisture mapping, combined diversity+spatial
- **Chaos Tests (8)**: Large counts, sparse data, co-located points, extrapolation, repeated ops
- **Fault Tests (8)**: Empty inputs, NaN/Inf handling, invalid parameters, edge cases
- **Precision Tests (3)**: Shannon/Simpson accuracy suite, Kahan summation verification

Total: **37 passing tests** validating the unified math library across all springs

#### Critical Bug Fixes

- **`log_f64()` coefficients halved** (`math_f64.wgsl`) — wetSpring discovery:
  - Root cause: atanh series coefficients were `2/3, 2/5, 2/7...` but should be `1/3, 1/5, 1/7...`
  - The outer `2 * s * (1 + s² * p)` already provides the factor of 2
  - Effect: ~1e-3 precision → ~1e-15 precision
  - Validated by: wetSpring Shannon entropy (`counts=[10,20,30,40] → 1.27985422...`)
  - Discovery: wetSpring life science validation (GPU vs CPU Shannon entropy)

- **`zero + literal` pattern documented**:
  - `f64(0.333...)` truncates through f32, losing ~7 digits
  - Correct pattern: `let zero = x - x; let c = zero + 0.333...;`
  - Updated GOTCHAS in `math_f64.wgsl` header

- **Native f64 builtins clarified**:
  - WORKS: `sqrt`, `abs`, `min`, `max`, `floor`, `ceil`
  - REJECTED by NVVM: `log`, `exp`, `pow`, `sin`, `cos` (not in WGSL spec)

- **`target` WGSL reserved keyword** (`batched_bisection_f64.wgsl`) — hotSpring discovery:
  - Root cause: `target` is a WGSL reserved keyword, naga rejects shader
  - Fix: Renamed `target` → `target_val` in `polynomial_test()` function
  - Impact: All BCS bisection GPU calls now work

- **`from_adapter_index()` not requesting SHADER_F64** (`wgpu_device.rs`) — hotSpring discovery:
  - Root cause: Device created with `Features::empty()` even when adapter supports f64
  - Symptom: "Using f64 values requires FLOAT64 flag" error on any f64 shader
  - Fix: Inspect `adapter.features()` and request SHADER_F64/F16/TIMESTAMP_QUERY
  - Impact: All `WgpuDevice` creation paths now properly enable f64 support

#### Added

#### Added

- **Platform-Agnostic Path Resolution** (`toadstool_common::platform_paths`):
  - `PlatformPaths` — XDG-compliant path resolution (runtime, data, cache, temp)
  - `PathEnv` — Environment snapshot for testability
  - Platform detection: Linux, macOS, Windows, Android, WASM
  - ToadStool-specific: `toadstool_socket()`, `primal_socket()`, `biomeos_runtime_dir()`
  - Eliminates all hardcoded `/run/user/`, `/tmp/` paths

- **TOML Configuration Support** (ecoBin preferred format):
  - `load_biome_manifest()` — Supports both TOML (preferred) and YAML (legacy)
  - `SecurityPolicyManager` — Loads/saves TOML with YAML fallback
  - `manifest_to_toml()` — TOML rendering for templates
