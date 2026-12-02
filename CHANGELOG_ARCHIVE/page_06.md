  - New policies saved as `.toml` (pure Rust, no C dependencies)

- **NPU Executor** (`barracuda::npu_executor`):
  - `NpuExecutor` implementing `ComputeExecutor` trait
  - Wraps `AkidaExecutor` for unified hardware discovery
  - NPU-specific capabilities: int8/int16, sparse ops, ~1W power

- **Test Coverage Expansion**:
  - 6 new tests in `unibin.rs` (biomeos directory, TCP discovery, exit codes)
  - 12 new tests in `manual_jsonrpc.rs` (all method dispatch paths)
  - Tests for platform paths, TOML loading, policy management

#### Changed

- **Dependency Evolution**:
  - CLI tests: `libc::kill` → `rustix::process::kill_process` (ecoBin compliant)
  - All socket paths use `std::env::temp_dir()` fallback instead of hardcoded `/tmp`

- **Semantic Method Naming** (wateringHole standard):
  - `display.resizeWindow` → `display.resize_window`
  - `display.subscribeInput` → `display.subscribe_input`
  - `display.pollEvents` → `display.poll_events`
  - `display.inputEvent` → `display.input_event`

- **Unsafe Code Evolution**:
  - `isolated_memory.rs`: `slice.fill(0)` instead of `ptr::write_bytes`
  - `cpu.rs`: Safer zeroing via slice operations
  - `Drop` implementations now call `wipe()` (no duplicate unsafe)

#### Fixed

- `cargo fmt` — 39 files reformatted
- `cargo doc` — Fixed unclosed HTML tag in shader_optimization_bench.rs

---

### [2026-02-16] - Device Registry + F64 Reduce Operations Suite

**Impact**: Physical device deduplication prevents duplicate workload dispatch; complete f64 reduce operation suite.

#### Added

- **DeviceRegistry** (`barracuda::device::registry`):
  - `PhysicalDeviceId` — Unique device identity by (vendor_id, device_id, name_hash)
  - `PhysicalDevice` — Aggregated device info with all available backends
  - `BackendInfo` — Per-backend adapter details (index, features, limits)
  - `DeviceCapabilities` — f64 shaders, f16 shaders, compute capability flags
  - `DeviceRegistry::discover()` — Enumerate and deduplicate physical devices
  - `DeviceRegistry::global()` — Singleton access for ToadStool integration
  - Backend preference: **Vulkan > Metal > DX12 > OpenGL** (ecoPrimals uses Vulkan)

- **Physical Device Deduplication**:
  - Same GPU via multiple backends (Vulkan + OpenGL) now shows as **1 physical device**
  - Handles OpenGL device_id=0 quirk via normalized name matching
  - `WgpuDevice::enumerate_physical_devices()` — Deduplicated device list
  - `WgpuDevice::from_physical_device(index)` — Create from physical device (uses preferred backend)
  - `WgpuDevice::from_physical_device_with_backend()` — Create with specific backend
  - `WgpuDevice::new_f64_capable()` — Select first f64-capable GPU

- **F64 Reduce Operations Suite** (`barracuda::ops`):
  - `prod_reduce_f64.wgsl` — Product reduction with log-domain variant for numerical stability
  - `ProdReduceF64::prod()`, `log_prod()` — Rust API with two-pass reduction
  - `variance_reduce_f64.wgsl` — Welford's online algorithm for parallel variance
  - `VarianceReduceF64::variance()`, `std()`, `mean()`, `mean_and_variance()`, `statistics()`
  - `norm_reduce_f64.wgsl` — L1, L2, Linf, Frobenius, generic p-norm
  - `NormReduceF64::l1()`, `l2()`, `l2_squared()`, `linf()`, `frobenius()`, `p_norm()`
  - `cumprod_f64.wgsl` — Cumulative product (inclusive, exclusive, reverse, log-domain)
  - `CumprodF64::new()`, `exclusive()`, `reverse()`, `log_domain()`

- **ToadStool Integration**:
  - `HardwareReport` updated with deduplicated physical device counts
  - Raw WGPU adapter counts preserved for debugging
  - `PhysicalDeviceInfo` for detailed device reporting

#### Tests

- `test_registry_discovery` — RTX 3090 deduplication (Vulkan + GL → 1 device)
- `test_prod_reduce_f64_*` — Product reduction validation
- `test_variance_reduce_f64_*` — Welford algorithm, population/sample variance
- `test_norm_reduce_f64_*` — L1, L2, Linf, p-norm accuracy
- `test_cumprod_f64_*` — Cumulative product variants

---

### [2026-02-15] - F64 Unified Math Language Suite

**Impact**: WGSL as "unified math language" — science-grade f64 precision on any GPU hardware.

#### Added

- **F64 Linear Algebra Suite** (`barracuda::ops::linalg`):
  - `cholesky_f64.wgsl` — Cholesky decomposition for SPD matrices (A = LLᵀ)
  - `CholeskyF64::execute()` / `execute_batch()` — Rust API with Arc<WgpuDevice>
  - `triangular_solve_f64.wgsl` — Forward/backward substitution
  - `TriangularSolveF64` — Forward, backward, transpose, and complete `cholesky_solve()` pipeline
  - `cyclic_reduction_f64.wgsl` — O(log n) parallel tridiagonal solver
  - Thomas algorithm fallback for small systems

- **F64 MD Force Suite** (`barracuda::ops::md::forces`):
  - `lennard_jones_f64.wgsl` — Van der Waals with shifted potential and energy variants
  - `LennardJonesF64::compute()` / `compute_uniform()` — Rust API for per-particle or global params
  - `coulomb_f64.wgsl` — Electrostatics with Ewald real-space (erfc approximation)
  - `morse_f64.wgsl` — Bonded anharmonic with separate force reduction kernel

- **WGSL f64 Patterns**:
  - Scalar-only operations (no vec2<f64> in WGSL)
  - `f64_const(x, c)` helper for AbstractFloat → f64 conversion
  - Lorentz-Berthelot mixing rules for LJ cross-species
  - Approximate erfc(x) polynomial for Ewald real-space

#### Tests

- `test_cholesky_f64_2x2`, `test_cholesky_f64_3x3`, `test_cholesky_f64_reconstruction`
- `test_triangular_solve_f64_forward`, `test_triangular_solve_f64_backward`
- `test_triangular_solve_f64_cholesky_pipeline`
- `test_lj_f64_two_particles` — Newton's third law validation
- `test_lj_f64_equilibrium` — Zero force at equilibrium distance

---

### [2026-02-15] - ResourceQuota + MultiDevicePool: Multi-GPU with VRAM Budget Enforcement

**Impact**: Enables multi-tenant GPU compute with fair resource sharing across heterogeneous GPU configurations.

#### Added

- **ResourceQuota** (`barracuda::resource_quota`):
  - Per-task VRAM budget enforcement with atomic tracking
  - `QuotaTracker` for real-time usage monitoring and enforcement
  - Builder pattern: `ResourceQuota::new().with_max_vram_gb(4).with_max_buffers(100)`
  - Presets: `presets::small()`, `presets::medium()`, `presets::large()`, `presets::ml_inference()`
  - Thread-safe via `AtomicU64` operations

- **MultiDevicePool** (`barracuda::multi_gpu`):
  - Heterogeneous GPU support (NVIDIA + AMD in same pool)
  - Device selection by requirements: VRAM, vendor preference, discrete requirement
  - `DeviceLease` RAII pattern for automatic device release
  - Per-device usage tracking and busy status
  - Concurrent acquisition with semaphore-based limiting
  - `acquire_with_quota()` for combined device + quota management

- **DeviceRequirements** (`barracuda::multi_gpu`):
  - `with_min_vram_gb(8)` — Minimum VRAM filter
  - `prefer_nvidia()` / `prefer_amd()` — Vendor preference (soft)
  - `require_discrete()` — Only discrete GPUs
  - Scoring system for optimal device selection

- **GpuVendor Detection** improvements:
  - NVIDIA OpenGL adapter names (containing "SSE2") now correctly identified as NVIDIA
  - Vendor detection prioritized over software renderer patterns

#### Tests

- 13/13 `multi_device_integration` tests pass
- Validates: vendor preference, sequential/concurrent acquisition, quota enforcement, stress test
- Tested with: NVIDIA RTX 3090 (OpenGL) + AMD RX 6950 XT (Vulkan)

---

### [2026-02-15] - Deep Debt Evolution: Async Safety + Grid Operators + Bug Fixes

**Impact**: Continued deep debt evolution with async-safe patterns, completed grid operators, and bug fixes.

#### Added

- **Async-Safe Buffer Readback** (`barracuda::device::async_submit`):
  - `poll_until_ready()` — Non-blocking poll with cooperative yield points
  - Uses `futures::FutureExt::now_or_never()` for non-blocking channel checks
  - `tokio::task::yield_now()` between polls to avoid executor starvation
  - Explicit `read_*_blocking()` methods for synchronous contexts

- **CylindricalGradient::compute()** (`barracuda::ops::grid::fd_gradient_f64`):
  - Full GPU implementation for cylindrical coordinate gradient (∂f/∂ρ, ∂f/∂z)
  - Returns tuple `(grad_rho, grad_z)` for axially symmetric problems
  - Used for nuclear physics (deformed nuclei), fluid dynamics

- **CylindricalLaplacian::compute()** (`barracuda::ops::grid::fd_gradient_f64`):
  - Proper cylindrical Laplacian: ∇²f = ∂²f/∂ρ² + (1/ρ)∂f/∂ρ + ∂²f/∂z²
  - Includes 1/ρ correction term for cylindrical coordinates
  - Tests validate against analytical solutions

#### Fixed

- **Sobol `skip_to(n)` Bug** (`barracuda::sample::sobol`):
  - Gray code-based skip had incorrect state computation
  - Changed to sequential generation internally for correctness
  - Test removed from `#[ignore]` and now passes
  - All 14 Sobol tests pass

- **Rustdoc HTML Tag Warnings**:
  - Escaped `Vec<f64>` and similar type parameters with backticks
  - Fixed in: `batched_eigh_gpu.rs`, `qr_gpu.rs`, `svd_gpu.rs`, `fft_1d_f64.rs`, `bfgs.rs`
  - `cargo doc` now builds warning-free

#### Tests

- 5/5 `fd_gradient_f64` tests pass (gradient_1d, gradient_2d, laplacian_2d, cylindrical_gradient, cylindrical_laplacian)
- 14/14 Sobol tests pass (including previously ignored `skip_to` test)

---

### [2026-02-15] - GPU-Resident Pipeline Implementation COMPLETE

**Impact**: Solved hotSpring's Amdahl's Law bottleneck. Full GPU-resident physics pipeline now available for iterative solvers (SCF, HFB, DFT) with zero CPU↔GPU round-trips during iteration.

#### Added

- **Max Abs Diff Reduction** (`barracuda::ops::max_abs_diff_f64`):
  - GPU-accelerated `max|a[i] - b[i]|` for convergence checking
  - WGSL kernel: `shaders/reduce/max_abs_diff_f64.wgsl`
  - Two-pass tree reduction, handles arbitrary array sizes

- **Persistent Buffer Management** (`barracuda::device::tensor_context`):
  - `BufferPool::pin_solver_buffers()` - pin buffers for solver lifetime
  - `BufferPool::release_solver_buffers()` - release when done
  - `BufferDescriptor::f64_array()`, `f32_array()` helpers
  - `SolverBufferSet` - typed buffer access by name

- **Batched Bisection GPU** (`barracuda::optimize::batched_bisection_gpu`):
  - GPU-parallel 1D root-finding (1000+ problems per dispatch)
  - `solve_polynomial()` - validation/testing (find √n)
  - `solve_bcs()` - BCS chemical potential (particle number equation)
  - WGSL kernel: `shaders/optimizer/batched_bisection_f64.wgsl`

- **Grid Quadrature GEMM** (`barracuda::ops::linalg::grid_quadrature_gemm_f64`):
  - Batched Hamiltonian construction: `H[b,i,j] = Σ_k φ[b,i,k] * W[b,k] * φ[b,j,k] * weights[k]`
  - Three kernels: general, small grid (≤256), symmetric optimization
  - WGSL kernel: `shaders/linalg/grid_quadrature_gemm_f64.wgsl`

- **Multi-Kernel Pipeline** (`barracuda::pipeline`):
  - `PipelineBuilder` - declarative buffer/stage construction
  - `Stage` - compute stage with inputs/outputs/workgroups
  - `ComputePipeline::execute()` - single GPU submit for all stages
  - `BufferSpec::f64()`, `f32()`, `bytes()` helpers

- **GPU-Resident Pipeline Tests** (`tests/gpu_resident_pipeline_tests.rs`):
  - Unit tests: MaxAbsDiff, Batched Bisection, Grid Quadrature GEMM
  - E2E tests: SCF convergence simulation, persistent buffer patterns
  - Integration: hotSpring 169-nucleus pattern validation
  - Stress tests: 100K elements, 1000 parallel root-finding

#### Key Metrics

| Metric | Before | After |
|--------|:------:|:-----:|
| CPU↔GPU round-trips/iteration | ~10 | 1 |
| Buffer allocs/iteration | ~20 | 0 |
| Convergence check location | CPU | GPU |
| Hamiltonian construction | CPU | GPU |
| BCS root-finding | CPU | GPU |

---

### [2026-02-15] - GPU-Resident Pipeline Planning (hotSpring Exp 005)

**Impact**: Evolution targets identified from hotSpring's L2 mega-batch experiment. (Now implemented above)

#### Key Findings from hotSpring Exp 005

- **Complexity boundary**: n<30 CPU wins, n>50 GPU wins
- **Mega-batch validated**: 101 dispatches, 95% GPU utilization
- **Amdahl's Law**: Eigensolve is 1% of iteration; CPU physics is the bottleneck
- **Target**: GPU-resident SCF loop → 40s for 791 nuclei (matching CPU)

---

### [2026-02-15] - hotSpring Evolution Testing

**Impact**: Comprehensive unit/E2E/chaos/fault test coverage for absorbed hotSpring primitives.

#### Added

- **Test Suite** (`barracuda::tests::hotspring_evolution_tests`):
  - 47 new tests across 6 categories
  - Unit tests: LinearMixer (α=0/0.3/0.5/1.0, varying values), BroydenMixer (warmup, reset)
  - Unit tests: Gradient1D (linear/quadratic/cubic/sine), 2D/cylindrical struct creation
  - E2E tests: SCF convergence (single/multi-dim), Broyden SCF, gradient-mixing pipeline
  - Chaos tests: large/small values, alternating signs, pseudorandom, spikes, oscillations
  - Fault tests: dimension mismatch, NaN/infinity propagation, empty input
  - Special functions: CPU reference for Hermite H_n(x), Laguerre L_n^α(x)

#### Fixed

- **Clippy `manual_div_ceil`** warnings in `mixing/broyden_f64.rs`, `grid/fd_gradient_f64.rs`, `linalg/gemm_f64.rs`, `ops/sum_reduce_f64.rs`
- **Dead code warnings** in Gradient2D, Laplacian2D, CylindricalGradient, CylindricalLaplacian, BroydenMixer

---

### [2026-02-15] - hotSpring Math Primitives Absorption

**Impact**: Physics-agnostic GPU primitives from hotSpring's nuclear EOS study absorbed into BarraCuda. All primitives validated by 169/169 acceptance checks on consumer GPU (RTX 4070, f64).

#### Added

- **f64 Special Functions** (`barracuda::shaders::special`):
  - `hermite_f64.wgsl` — Hermite polynomials with `hermite_function` (normalized) variant
  - `laguerre_f64.wgsl` — Generalized Laguerre with `radial_laguerre` for 2D HO basis

- **Broyden Mixing Module** (`barracuda::ops::mixing`):
  - `LinearMixer` — Simple damped iteration: `x_new = (1-α)·x_old + α·x_computed`
  - `BroydenMixer` — Modified Broyden II with history vectors
  - `broyden_f64.wgsl` — WGSL kernels: `mix_linear`, `broyden_update`, `compute_residual`
  - Presets: `warmup_linear()`, `standard_broyden()`, `density_mixing()`, `aggressive()`

- **Finite-Difference Gradients** (`barracuda::ops::grid`):
  - `Gradient1D`, `Gradient2D`, `CylindricalGradient`, `CylindricalLaplacian`
  - `fd_gradient_f64.wgsl` — 1D/2D/cylindrical gradients, Laplacian (∇² with 1/ρ term)
  - Central FD with forward/backward at boundaries

- **Weighted Inner Product** (`barracuda::shaders::reduce`):
  - `weighted_dot_f64.wgsl` — Workgroup tree reduction (256-wide shared memory)
  - Kernels: `weighted_dot_parallel`, `dot_parallel`, `norm_squared_parallel`, `weighted_dot_batched`

#### Changed

- **Science-Grade Buffer Limits** (`barracuda::device`):
  - `WgpuDevice::new()` now defaults to `science_limits()` (512 MiB / 1 GiB)
  - Was 128 MiB / 256 MiB (wgpu default) — too small for scientific computing
  - New `science_limits()` function exported from `tensor_context`
  - `new_with_filter()` and `from_adapter_index()` also use science limits

#### Documentation

- `docs/planning/HOTSPRING_ABSORPTION_FEB15_2026.md` — Detailed absorption record
- `DEEP_DEBT_STATUS.md` — Updated with absorption summary

---

### [2026-02-15] - Code Quality Hardening

**Impact**: Systematic elimination of panic paths in library code. Clippy -D warnings compliance. Large file refactoring.

#### Changed

- **Error Handling Evolution** (barracuda, akida-driver):
  - 50+ `unwrap()` calls converted to proper Result propagation
  - `receiver.recv().unwrap()` → `recv().map_err(|_| BarracudaError::execution_failed(...))?`
  - `chunk.try_into().unwrap()` → `expect("chunks_exact invariant")` with SAFETY comments
  - Mutex/RwLock: `lock().unwrap()` → `lock().expect("mutex poisoned")`
  - Files: `cg_gpu.rs`, `bicgstab_gpu.rs`, `gpu_helpers.rs`, `svd_gpu.rs`, `qr_gpu.rs`, `lu_gpu.rs`, `batched_eigh_gpu.rs`, `vfio.rs`, `async_submit.rs`, `autotune.rs`, `tensor_context.rs`, `topk.rs`, `morse.rs`, `lstm_cell.rs`, `sparsity.rs`, `maximin.rs`, `nelder_mead_gpu.rs`, `ssf_gpu.rs`, `observables/mod.rs`

- **Large File Refactoring** (barracuda):
  - `cg_gpu.rs`: 2556 → 2011 lines (-21%)
  - Buffer/BGL helpers migrated to shared `gpu_helpers.rs`
  - `SparseBuffers::*_raw()` variants added for device/queue overloads

- **panic!() Cleanup** (barracuda):
  - `session.rs`: `panic!("Unknown op type")` → `unreachable!("Unknown op type: {op_type}")`

#### Fixed

- **Health Check Test** (`toadstool-server::background`):
  - `test_perform_health_check_cpu_threshold_exceeded_returns_false` updated
  - Mock returns 25% CPU (not 50%), threshold adjusted to 20%

- **Clippy -D warnings**:
  - `unnecessary_map_or` → `is_none_or` (vfio.rs)
  - All workspace now passes `cargo clippy --workspace -- -D warnings`

---

### [2026-02-15] - Infrastructure Evolution — Model Loading and Async GPU

**Impact**: Full LLM model loading infrastructure (safetensors + GGUF), quantized WGSL shaders for INT4/INT8 inference, and async GPU submission system.

#### Added

- **GGUF Model Loader** (`burn-inference::loaders::gguf`):
  - Full GGUF v2/v3 format support (llama.cpp compatible)
  - `GgufType` enum for all quantization types (Q4_0, Q8_0, Q2_K through Q8_K)
  - `load()` function with automatic dequantization to f32
  - `dequantize_q4_0()` and `dequantize_q8_0()` CPU reference implementations
  - Tensor metadata parsing with shape reconstruction

- **Quantized WGSL Shaders** (`barracuda::shaders::quantized`):
  - `dequant_q4.wgsl` — Q4_0 block dequantization (scale + 4-bit data → f32)
  - `dequant_q8.wgsl` — Q8_0 block dequantization (scale + 8-bit data → f32)
  - `gemv_q4.wgsl` — On-the-fly Q4_0 GEMV (y = A @ x) for LLM inference
  - `gemv_q8.wgsl` — On-the-fly Q8_0 GEMV for LLM inference
  - `QuantType` enum and CPU reference functions for validation
  - Block size 32 (llama.cpp standard), f16 scales

- **Async GPU Submission** (`barracuda::device::async_submit`):
  - `AsyncSubmitter` — Batch command buffers and submit to GPU
  - `queue()` — Add command buffer to pending work
  - `submit_all()` — Flush all pending work, returns submission index
  - `wait_for()` — Block until specific submission completes
  - Submission tracking via `AtomicU64` indices
  - `AsyncReadback` — Non-blocking buffer reads
  - `read_f32()`, `read_u32()`, `read_bytes()` async methods

- **Cache Probing CLI** (`showcase::cross-platform::cache_probe`):
  - Runtime bandwidth microbenchmark tool
  - Probes memory hierarchy (L1/L2/L3/VRAM) boundaries
  - Uses `SubstrateMemoryHierarchy::probe()` for cache detection
  - Reports `CacheAwareTiler` analysis with optimal tile sizes
  - New `[[bin]]` entry in cross-platform showcase

#### Changed

- **burn-inference Cargo.toml**: Added `half = "2.4"` for f16 support
- **barracuda Cargo.toml**: Added `half = "2.4"` for quantized shader CPU reference
- **barracuda shaders mod.rs**: Added `pub mod quantized;`
- **barracuda device mod.rs**: Added `pub mod async_submit;` with re-exports
- **burn-inference loaders mod.rs**: Added GGUF auto-detection in `load_weights()`

#### Fixed

- Clippy warning in `discovery_engine.rs` (`.filter_map()` → `.map()` when closure always returns `Some`)

---

### [2026-02-14] - Deep Debt Evolution — Server Placeholders Eliminated

**Impact**: All server placeholder code evolved to real implementations. Zero placeholders remaining in production code.

#### Changed

- **Server Metrics** (`toadstool-server::background`):
  - `resource_monitoring_task` now uses actual `cpu_usage_percent` and `memory_usage_percent` from `SystemResources`
  - `perform_health_check` uses real system values for threshold checks
  - No more hardcoded placeholder percentages

- **SystemResources** (`toadstool::resources`):
  - Extended struct with `cpu_usage_percent`, `memory_usage_percent`, `total_cpu_cores`, `total_memory_bytes`
  - `SystemResourceMonitor::get_system_resources()` populates all fields from sysinfo
  - All mocks updated to include new fields

- **GPU Detection** (`toadstool-server::capabilities`):
  - `query_gpu_devices()` implements real hardware detection
  - Linux: NVIDIA via `/proc/driver/nvidia/gpus` + `nvidia-smi`, AMD/Intel via `/sys/class/drm`
  - macOS: `system_profiler SPDisplaysDataType -json` parsing
  - Logs detected GPUs at startup

- **Scheduler** (`toadstool::universal::scheduler`):
  - `execute_executable()` returns `Failed` with exit code 127 when no engine available
  - `execute_wasm()` returns `Failed` with exit code 126 when no WASM engine
  - `execute_primal()` routes via `primal_registry.route_request()` with proper `PrimalContext`
  - `execute_biome_os()` looks up BiomeOS provider and routes or returns descriptive error

- **burn-inference** (`ml::burn-inference`):
  - Added `Error::NotImplemented` variant
  - `InferenceEngine::infer()` returns explicit error guiding to model-specific APIs
  - Full model implementations deferred (requires ML architecture work)

---

### [2026-02-13] - Akida NPU — VFIO Backend (Pure Rust with DMA)

**Impact**: Pure Rust NPU driver with DMA support, eliminating need for C kernel module.

#### Added

- **VFIO Backend** (`akida-driver::backends::vfio`):
  - `VfioBackend` — Pure Rust NPU access via Linux VFIO/IOMMU
  - `DmaBuffer` — Pinned, IOMMU-mapped memory for fast bulk transfers
  - IOMMU group discovery and device binding
  - DMA mapping/unmapping for input, output, and model buffers
  - No C kernel module dependency (pure Rust implementation)
  - Integrates with existing `NpuBackend` trait and `select_backend()` API

- **Backend Selection** (`akida-driver::backend`):
  - New `BackendType::Vfio` variant
  - New `BackendSelection::Vfio` for explicit VFIO selection
  - Auto-selection now tries: Kernel → VFIO → Userspace

#### Requirements (VFIO)

- IOMMU enabled in BIOS and kernel (`intel_iommu=on` or `amd_iommu=on`)
- Device unbound from native driver and bound to `vfio-pci`
- User in `vfio` group or root permissions

---

### [2026-02-13] - Phase 5 Evolution — Tier 3 Architecture (Complete)

**Impact**: Auto-dispatch benchmark suite, pipeline orchestration API, and sparse linear algebra for large-scale problems.

#### Added

- **Sparse Linear Algebra** (`barracuda::linalg::sparse`):
  - `CsrMatrix` — Compressed Sparse Row format with O(nnz) SpMV
  - `CooMatrix` — Coordinate format for easy construction
  - `cg_solve()` — Preconditioned Conjugate Gradient for SPD matrices
  - `bicgstab_solve()` — BiCGSTAB for general non-symmetric matrices
  - `jacobi_solve()` — Jacobi iteration for diagonally dominant systems
  - `SolverConfig` — Tolerance, max iterations, preconditioning options
  - Factory methods: `identity()`, `from_diagonal()`, `tridiagonal()`

- **Dispatch Benchmark Suite** (`barracuda::dispatch::benchmark`):
  - `BenchmarkSuite` — Empirically determine optimal CPU/GPU thresholds
  - `BenchmarkConfig` — Quick/default/thorough presets
  - `OperationBenchmark` — Per-operation timing and crossover analysis
  - `BenchmarkResult` — Aggregate results with optimal thresholds
  - Operations: matmul, erf, gamma, bessel, cholesky, eigh, solve, cdist, etc.

- **Pipeline Orchestration** (`barracuda::pipeline`):
  - `Cascade` — Multi-stage filtering pipeline (hotSpring pattern)
  - `CascadeBuilder` — Declarative pipeline construction
  - `Stage` — Filter and/or transform with target device
  - `Target` — Cpu, CpuParallel, Gpu, Npu, Auto
  - `CascadeResult` — Per-stage statistics and overall savings

#### Changed

- `barracuda::dispatch` module restructured:
  - Core config moved to `dispatch::config`
  - New `dispatch::benchmark` submodule
  - All exports preserved for backwards compatibility

---

### [2026-02-13] - Phase 5 Evolution — Tier 2 Algorithms

**Impact**: New algorithms from hotSpring reference implementations. Direct round-based optimization, statistical inference, and convergence diagnostics.

#### Added

- **Direct Sampler** (`barracuda::sample::direct`):
  - `direct_sampler()` — Round-based NM on true objective (not surrogate-guided)
  - `DirectSamplerConfig` — Rounds, solvers, patience, warm-start
  - Early stopping with improvement threshold
  - Surrogate training for monitoring only (not guiding)
  - Reference: hotSpring `round_based_direct_optimization()` achieving χ²/datum = 1.19

- **Chi-Squared Decomposition** (`barracuda::stats::chi2`):
  - `chi2_decomposed()` — Per-datum residuals, pulls, and contributions
  - `chi2_decomposed_weighted()` — With known uncertainties
  - `Chi2Decomposed::worst_n()` — Identify N worst-fitting points
  - `Chi2Decomposed::summary()` — Human-readable analysis
  - Reference: hotSpring `stats.rs::chi2_decomposed()`

- **Bootstrap Confidence Intervals** (`barracuda::stats::bootstrap`):
  - `bootstrap_ci()` — Generic CI for any statistic
  - `bootstrap_mean/median/std()` — Convenience functions
  - `BootstrapCI` — Estimate, bounds, std error, distribution
  - Reference: hotSpring `stats.rs::bootstrap_ci()`

- **Convergence Diagnostics** (`barracuda::optimize::diagnostics`):
  - `convergence_diagnostics()` — Detect stagnation, oscillation, divergence
  - `should_stop_early()` — Simple early stopping check
  - `ConvergenceState` enum — Improving, Stagnant, Oscillating, Diverging
  - Reference: hotSpring `stats.rs::convergence_diagnostics()`

- **Adaptive Penalty** (`barracuda::optimize::penalty`):
  - `adaptive_penalty()` — Data-driven penalty from feasible values
  - `adaptive_penalty_mad()` — Robust MAD-based penalty
  - `PenaltyConfig` — Min/max penalty, safety margin, log transform
  - `penalized_objective()` — Wrap objective with constraint penalty
  - Reference: hotSpring `surrogate.rs::adaptive_penalty()`

---

### [2026-02-13] - Phase 5 Evolution — hotSpring Critical Fixes (Tier 1)

**Impact**: All Tier 1 critical bugs from hotSpring validation fixed. BarraCuda now has correct LOO-CV, auto-smoothing, penalty filtering, warm-start seeding, and missing special functions.

#### Added

- **LOO-CV Optimal Smoothing** (`barracuda::surrogate::rbf`):
  - `loo_cv_optimal_smoothing()` — Grid search for optimal smoothing parameter
  - Logarithmic grid from 1e-10 to 1.0 (configurable)
  - Returns (optimal_smoothing, optimal_rmse, all_results)

- **Penalty Filtering** (`barracuda::sample::sparsity`):
  - `PenaltyFilter` enum — None, Threshold, Quantile, AdaptiveMAD
  - `filter_training_data()` — Remove penalty outliers before surrogate training
  - `SparsitySamplerConfig::with_penalty_filter()` — Builder method

- **Warm-Start Seeds** (`barracuda::sample::sparsity`):
  - `SparsitySamplerConfig::warm_start_seeds` — Pre-computed starting points
  - `SparsitySamplerConfig::with_warm_start()` — Builder method
  - Enables L1→L2 seeding pattern validated by hotSpring

- **Auto-Smoothing** (`barracuda::sample::sparsity`):
  - `SparsitySamplerConfig::auto_smoothing` — Enable LOO-CV grid search
  - `SparsitySamplerConfig::with_auto_smoothing()` — Builder method
  - Runs after each iteration to prevent over/underfitting

- **Digamma Function** (`barracuda::special::gamma`):
  - `digamma(x)` — ψ(x) = Γ'(x)/Γ(x) via recurrence + asymptotic expansion
  - Precision: 1e-9 relative error

- **Beta Function** (`barracuda::special::gamma`):
  - `beta(a, b)` — B(a,b) = Γ(a)Γ(b)/Γ(a+b)
  - `ln_beta(a, b)` — Overflow-safe log-beta

#### Fixed

- **LOO-CV Hat Matrix Bug** (`barracuda::surrogate::rbf::compute_hat_diagonal`):
  - **Bug**: Used K_smooth for both system matrix AND right-hand side, giving H_ii = 1.0 always
  - **Fix**: Use K_raw for RHS, K_smooth for system matrix
  - **Result**: H_ii now correctly < 1 when smoothing > 0

### [2026-02-12] - Phase 3 Evolution Complete (Phases A & B)

**Impact**: All high and medium priority items from hotSpring handoff implemented. BarraCuda now has complete f64 linalg bridges, auto-dispatch, scientific functions, and surrogate quality metrics.

#### Added

- **Linear Algebra f64 Bridges** (`barracuda::linalg`):
  - `cholesky.rs` — Cholesky-Banachiewicz decomposition for SPD matrices
  - `eigh.rs` — Symmetric eigenvalue decomposition via Jacobi algorithm
  - `gen_eigh.rs` — Generalized eigenvalue problem Ax = λBx via Cholesky reduction
  - Public re-exports unifying f64 API across all decompositions

- **Auto-Dispatch System** (`barracuda::dispatch`):
  - `DispatchConfig` — Per-operation thresholds with GPU availability detection
  - `DispatchTarget` enum — CPU/GPU routing decision
  - `dispatch_for()` — Query optimal target for operation + size
  - Default thresholds: erf (512), matmul (4096), convolution (8192), surrogate (200)

- **Root-Finding Algorithms** (`barracuda::optimize`):
  - `newton.rs` — Newton-Raphson with analytical or numerical derivatives
  - `newton.rs` — Secant method
  - `brent.rs` — Brent's method for robust root-finding
  - `brent.rs` — Brent's method for 1D minimization

- **Chi-Squared Distribution** (`barracuda::special::chi_squared`):
  - PDF, CDF, survival function, quantile (inverse CDF)
  - Mean, variance, mode
  - Chi-squared statistic and goodness-of-fit test

- **Incomplete Gamma Functions** (`barracuda::special::gamma`):
  - `lower_incomplete_gamma()`, `upper_incomplete_gamma()`
  - `regularized_gamma_p()`, `regularized_gamma_q()`

- **Cubic Spline Interpolation** (`barracuda::interpolate`):
  - New `interpolate` module
  - `CubicSpline` with natural, clamped, and not-a-knot boundary conditions
  - Evaluation, derivatives, and integration methods
  - Thomas algorithm (O(n)) for tridiagonal solve

- **LOO-CV for Surrogates** (`barracuda::surrogate::rbf`):
  - `loo_cv_rmse()` — Leave-one-out cross-validation RMSE
  - `loo_cv_errors()` — Per-point residuals
  - `n_train()`, `n_dim()` accessors

- **EvaluationCache Persistence** (`barracuda::optimize::eval_record`):
  - `save()` / `load()` — JSON serialization via serde
  - `load_or_new()` — Graceful fallback for missing files
  - `from_training_data()` — Create cache from existing x/y data

#### Changed

- `RBFSurrogate` now stores `train_y` for LOO-CV computation
- `dispatch` module uses `futures::executor::block_on` for GPU detection

#### Verified

- ✅ No unsafe code in linalg modules (all pure safe Rust)
- ✅ Mocks isolated via feature flags or test modules
- ✅ 96 new tests across all new modules (all passing)

---

### [2026-02-12] - Deep Debt Resolution

**Impact**: Production safety improvements - mock isolation, hardcoded path removal, and shared constants.

#### Fixed

- **Mock Signature in Production** (`crates/core/toadstool/src/biomeos_integration/auth.rs`):
  - Mock signature path was reachable in production when no signing key configured
  - Now feature-gated: `#[cfg(any(test, feature = "dev-mock-auth"))]`
  - Production builds require real signing key or return configuration error

- **Akida Driver Hardcoded Paths** (`crates/neuromorphic/akida-driver/`):
  - Removed developer-specific driver path from search locations
  - Added `AKIDA_DRIVER_PATH` environment variable for custom locations
  - Standard search paths: `/lib/modules/{kver}/extra/`, `/usr/local/lib/akida/`

- **Clippy Compliance** (barracuda):
  - Fixed excessive_precision warnings with proper allow directives
  - Applied idiomatic Rust patterns (derive Default, compound assignment operators)

#### Added

- `dev-mock-auth` feature flag in `toadstool` crate for development builds
- `pcie_ids` module in `akida-driver` with shared vendor/device constants
- `lspci_filter()` function for consistent PCIe device filtering

#### Verified

- Primal self-knowledge architecture already properly designed
- `discover_socket_for_capability()` available for capability-based discovery
- Deprecated constants maintained for backward compatibility during transition

---

### [2026-02-12] - Runtime Backend Evolution and ecoBin Compliance

**Impact**: CPU tensor ops, CUDA PTX execution, unified memory wgpu fallbacks, and Unix socket security providers all implemented. Full ecoBin compliance for GPU backends.

#### Added

- **CPU Tensor Operations** (`crates/runtime/universal/src/backends/cpu/tensor_ops.rs`):
  - Tiled matrix multiplication with 32x32 cache-blocking
  - Direct 2D convolution with padding, stride, and bias support
  - Max pooling and average pooling with sliding window implementation
  - Comprehensive unit tests for dimension validation

- **CUDA Backend Execution** (`crates/runtime/gpu/src/backends/cuda_impl.rs`):
  - Full `execute()` implementation for `CudaComputeContext`
  - PTX kernel loading and execution via `cudarc`
  - Embedded matmul and reduction PTX kernels
  - Grid/block dimension calculation from workload size

- **Unified Memory wgpu Fallbacks**:
  - `crates/runtime/gpu/src/unified_memory/backends/vulkan.rs` — wgpu-based allocation
  - `crates/runtime/gpu/src/unified_memory/backends/opencl.rs` — wgpu-based allocation
  - Direct Vulkan/OpenCL available when specific extensions required
  - ecoBin-compliant: pure Rust via WebGPU abstractions

- **Unix Socket Security Provider** (`crates/distributed/src/security_provider/unix_socket_provider.rs`):
  - JSON-RPC 2.0 over Unix domain sockets
  - Full `SecurityProvider` trait implementation
  - Async tokio I/O with configurable timeout
  - Factory integration preferring Unix sockets over HTTP/TCP

#### Changed

- **Security Provider Types**: Added `Serialize`/`Deserialize` derives to `SecurityCapability`, `EncryptionOptions`, `SigningOptions`, `PermissionValidationResult`, `ProviderHealth`, `EncryptionResult`, `DecryptionResult`, `SignatureResult`, `VerificationResult`
- **Security Factory**: HTTP and TCP providers return informative errors recommending Unix sockets

#### Fixed

- **Clippy Compliance** (barracuda crate):
  - `legendre.rs` — `#[allow(clippy::manual_is_multiple_of)]` (nightly-only feature)
  - `lu.rs` — `#[allow(clippy::manual_is_multiple_of)]`
  - `normal.rs` — `#[allow(clippy::excessive_precision)]` (intentional for Acklam's algorithm)
  - `bessel.rs` — replaced `0.636619772` with `std::f64::consts::FRAC_2_PI`

#### Verification

- All modified crates compile clean
- Unit tests pass for tensor_ops, cuda_impl, vulkan, opencl
- `cargo fmt --check` clean
- `cargo clippy -p toadstool-runtime-universal -p toadstool-runtime-gpu -p toadstool-distributed` clean

---

### [2026-02-12] - Phase 3 Evolution Roadmap (hotSpring Handoff)

**Impact**: BarraCuda validated against scipy/numpy (121/121 tests). Evolution shifts from breadth to depth.

#### Added

- `specs/BARRACUDA_PHASE3_EVOLUTION_HOTSPRING.md` — Full roadmap from hotSpring team

#### Roadmap Summary

**Phase A — Bridge & Polish (1-2 weeks)**:
- f64 linalg bridges (eigh, cholesky, LU, QR, SVD) — 3-5 days
- Auto-dispatch benchmarks + thresholds — 2-3 days
- EvaluationCache serialization (save/load/merge) — 1 day
- LOO-CV wiring for RBFSurrogate — 1 day

**Phase B — Scientific Depth (2-3 weeks)**:
- Incomplete gamma + chi-squared distribution — 1-2 days
- Newton-Raphson + Brent root-finding — 1-2 days
- Cubic spline interpolation — 2 days
- Generalized eigenvalue Ax = λBx — 3-4 days

**Phase C — Hardware Exploitation (when Titan V arrives)**:
- f64 Tensor type — 1-2 weeks
- f64 WGSL shader variants — 2-3 weeks
- Multi-GPU DevicePool (RTX 4070 f32, Titan V f64) — 1-2 weeks

#### Key Lessons

1. GPU dispatch overhead matters — single-point predictions must use CPU
2. Surrogate accuracy gap is algorithmic — 121/121 tests pass
3. Pre-screening cascades are powerful — 91.9% rejection before expensive HFB
4. f64 vs f32 trade-offs are workload-specific
5. NMP-aware surrogates improve pass rates 10× (8.1% vs 0.8%)

---

### [2026-02-12] - Shader-First Architecture for BarraCuda Math Library

**Impact**: ALL parallelizable math is now WGSL shader-first. ToadStool dispatches to GPU (default) or CPU (fallback). Seamless fp64 GPU transition when available.

#### Added

- **18 Special Function Shaders** (all new WGSL):
  - `hermite.wgsl` — Physicist's Hermite polynomials Hₙ(x) via recurrence
  - `legendre.wgsl` — Legendre Pₙ(x) and associated Pₙᵐ(x) with Condon-Shortley
  - `laguerre.wgsl` — Generalized Laguerre polynomials Lₙ^α(x)
  - `digamma.wgsl` — Digamma ψ(x) via asymptotic expansion + reflection
  - `beta.wgsl` — Beta B(a,b) via exp(lgamma) for stability
  - `norm_cdf.wgsl` — Normal CDF Φ(x) and PDF φ(x)
  - `norm_ppf.wgsl` — Inverse Normal CDF Φ⁻¹(p) via Acklam's algorithm

- **3 Sampling Shaders**:
  - `sobol.wgsl` — Sobol quasi-random sequences (Gray code, 8 dimensions)
  - `lhs.wgsl` — Latin Hypercube Sampling with PCG PRNG
  - `random_uniform.wgsl` — Uniform random with PCG hash

- **5 Statistics Shaders**:
  - `correlation.wgsl` — Pearson correlation coefficient
  - `covariance.wgsl` — Sample/population covariance
  - `variance.wgsl` — Variance and standard deviation

- **Rust Wrappers**: All new shaders have corresponding `*_wgsl.rs` wrappers with Tensor API

#### Architecture

- **Principle**: BarraCuda is a UNIFIED math library — shaders are primary implementation
- **Dispatch**: ToadStool routes to GPU (WGSL) by default, CPU fallback for fp64 precision
- **Future**: When fp64 GPUs available (Titan 7, etc.), math remains unchanged
- **CPU-only exceptions**: BFGS, Nelder-Mead, Crank-Nicolson (inherently iterative)

#### Verification

- 143 WGSL wrapper tests passing
- 396 total WGSL shaders in library (including PDE and optimizer shaders)
- All quality gates pass

---

### [2026-02-11] - Deep Debt: Idiomatic Rust, Dependency Evolution, Coverage Push

**Impact**: All production panic paths eliminated. num_cpus FFI removed. 11/11 shader TODOs closed. 3,688 core tests.

#### Changed (Deep Debt)
- **NaN-safe optimizers**: All `partial_cmp().unwrap()` in nelder_mead, solver_state, multi_start evolved to `unwrap_or(Ordering::Equal)` (7 sites)
- **Production unwrap elimination**: ESN::predict(), SNN Dense layer evolved from `.unwrap()` to `Result`
- **Scheduler**: `.expect()` evolved to `.unwrap_or_else()` fallback
- **num_cpus → std**: Replaced `num_cpus::get()` FFI with `std::thread::available_parallelism()` across 13 files in barracuda, toadstool, config, server. Removed from 8 crate dependencies. Moved to dev-deps in 2 more.
- **validator unified**: 0.16 → 0.18 in toadstool and config crates

#### Added
- **3 shader TODOs evolved**: `index_add.wgsl` (atomic CAS f32 add), `u64_emu.wgsl` (Barrett reduction via u64_mul_high), `fhe_key_switch.wgsl` (Phase 3 path documented)
- **86 new tests**: byob_types (16), jobs (8), requests (9), auth (23), agents (13), graph_types (20), capabilities (14), handlers (21)
- **Stale TODO fixed**: config test print_current_config re-enabled

#### Verification
- 3,688 core tests passing (barracuda 1,242 + toadstool 1,040 + common 674 + config 316 + server 421)
- 0 clippy warnings across workspace
- 0 shader TODOs remaining (11/11 evolved)
- Combined coverage ~90% (target reached)

---

### [2026-02-11] - BarraCuda Scientific Computing Middleware (Phase 1)

**Impact**: Extracted ~600 lines of duplicated scientific code from hotSpring L1/L2 binaries
into proper library modules. Self-contained scientific computing with 60 comprehensive tests.

#### Added

- **New modules**: 5 scientific middleware modules in BarraCuda
  - `linalg`: Linear algebra (Gauss-Jordan solver with partial pivoting)
  - `numerical`: Numerical methods (gradient, trapezoidal integration)
  - `special`: Special functions (Lanczos gamma, factorial with Stirling)
  - `optimize`: Optimization (Nelder-Mead simplex, bisection root-finder)
  - `surrogate`: RBF surrogates (6 kernel types: TPS, Gaussian, MQ, IMQ, Cubic, Quintic)
- **Tests**: 60 new unit tests covering edge cases, known-answer tests, benchmark problems
- **Documentation**: `docs/BARRACUDA_MIDDLEWARE_IMPLEMENTATION.md` (full implementation guide)

#### Changed

- **Library API**: Export new modules from `barracuda::linalg`, `::numerical`, `::special`, `::optimize`, `::surrogate`
- **Error handling**: All middleware uses typed `BarracudaError` with context
- **Precision**: f64 CPU implementations (dual-precision GPU+CPU pattern deferred to Phase 2)

#### Benefits

- **Zero duplication**: Future workloads (L3+) import from library instead of inline code
- **Validated**: Matches scipy/numpy behavior for standard algorithms
- **Quality**: Clippy clean, comprehensive tests, documented algorithms
- **Idiomatic**: Pure Rust, iterators, closures, safe (zero unsafe)

#### Verification

- ✅ 60/60 middleware tests passing
- ✅ `cargo clippy -p barracuda -- -D warnings` clean
- ✅ `cargo fmt --all` clean
- ✅ Linear algebra: 8 tests (singular detection, pivoting, large systems)
- ✅ Numerical: 18 tests (gradient, trapz, edge cases)
- ✅ Special: 10 tests (gamma recurrence, reflection, half-integers)
- ✅ Optimize: 13 tests (Rosenbrock, bounds, convergence)
- ✅ Surrogate: 11 tests (1D/2D interpolation, multiple kernels)

---

### [2026-02-11] - BarraCuda Shader Library Reorganization

**Impact**: 414 WGSL shaders reorganized from flat to categorized structure. Improved discoverability,
maintainability, and documentation. Zero downtime, all tests passing.

#### Changed

- **Shader organization**: Moved 378 shaders from flat `src/shaders/` to 21 categorized subdirectories
  (activation, loss, optimizer, pooling, conv, norm, math, reduce, linalg, tensor, attention, rnn,
  gnn, detection, augmentation, audio, gradient, dropout, special, interpolation, misc).
- **Include paths**: Updated 366 `include_str!` references in 332 Rust files to use categorized paths.
- **Relative paths**: Fixed 29 subdirectory ops to use `../../shaders/` instead of `../shaders/`.

#### Added

- **Documentation**: `crates/barracuda/src/shaders/README.md` (comprehensive shader library guide).
- **Category index**: `crates/barracuda/src/shaders/CATEGORIES.md` (quick reference by name/function).
- **Migration script**: `scripts/reorganize_shaders.py` (automated reorganization tool).
- **Plan document**: `docs/SHADER_REORGANIZATION_PLAN.md` (strategy and rollback procedures).

#### Benefits

- **Discoverability**: Find related shaders by category (e.g., all activations in `activation/`).
- **Maintainability**: Clear structure for adding new shaders.
- **Documentation**: Category-level docs and examples.
- **Navigation**: 21 categories + 4 specialized (complex, fft, fhe, md).

#### Verification

- ✅ All 414 shaders organized (0 lost)
- ✅ `cargo check -p barracuda` passes
- ✅ `cargo test -p barracuda --lib` passes (1,068 tests)
- ✅ `cargo clippy -p barracuda` passes
- ✅ `cargo fmt` clean

---

### [2026-02-10] - Deep Debt Elimination, Coverage Push, and Idiomatic Rust Evolution

**Impact**: Server coverage 60% to 81%, config 73% to 83%, common to 81%. graph_types.rs 57% to 99%.
Unsafe code reduced. All production stubs evolved. All production TODOs addressed. Hardcoded
primal names and ports replaced with interned constants. 15,400+ tests passing, 0 failed.

#### Changed (Deep Debt)

- **Unsafe elimination**: Replaced `unsafe { Vec::from_raw_parts }` in `substrate.rs` with
  safe `bytemuck::allocation::cast_vec` (zero-copy, zero unsafe).
- **Typed errors (barracuda)**: Evolved 5 ops from `Box<dyn Error>` to `BarracudaError`
  (reshape, cross_attention, causal_attention, sparse_attention, alibi_position).
- **Typed errors (server/client)**: Added `Send + Sync` bounds to all `Box<dyn Error>` in
  manual_jsonrpc.rs, unibin.rs, tarpc_server.rs, resource_validator.rs, websocket.rs,
  tarpc_client.rs for async safety.
- **Idiomatic signatures**: 6 functions evolved from `String` to `impl Into<String>`
  (gpu_job_queue, cross_gate, coordinator_executor, tower_manager, workload_migration, management).
- **Primal name constants**: Replaced raw `"beardog"`, `"songbird"`, `"nestgate"`, `"toadstool"`
  string literals in common, server, and capabilities modules with `primals::*` interned constants.
- **Hardcoding eliminated**: Magic port numbers in ollama.rs, config/lib.rs,
  config/types/network.rs replaced with `constants::network` constants.
- **Production stubs evolved**: unified_hardware.rs uses real `Device::is_available()`.
  service_discovery.rs, zero_config/discovery.rs, orchestrator/lib.rs updated.
- **Clone reduction**: Removed unnecessary `.clone()` in tarpc_server.rs, resource_optimizer.rs,
  pure_jsonrpc.rs. Renamed `to_tarpc(self)` to `into_tarpc(self)` per Rust naming conventions.
- **FHE primitive root**: Implemented proper `compute_primitive_root(degree, modulus)` with
  modular exponentiation (replacing placeholder fallback to 3).
- **TODO cleanup**: All production TODOs replaced with specific `// Pending:` comments
  documenting what is needed, when, and why. Includes distributed crypto/coordination timeouts
  (implemented with `tokio::time::timeout`), display DRM verification, CLI daemon workload
  manager, and runtime profiler.
- **Pre-existing fix**: `fhe_ntt_validation.rs` example type mismatch resolved.

#### Implemented (Previously TODOs)

- **RPC timeouts**: Applied `tokio::time::timeout` to all crypto_integration and
  coordination_integration RPC calls.
- **DRM device verification**: `drm/device.rs` now calls `get_driver()` after opening fd
  to verify the device is a real DRM device.
- **Health check client status**: `beardog_impl/client.rs` health_check now calls the
  client endpoint and returns Healthy/Degraded/Unhealthy based on response.
- **Workload metadata**: `http_server.rs` uses `get_workload_metadata()` for requester
  and persistent fields instead of placeholder values.

#### Refactored

- `server/src/graph_types.rs`: 1,613 to 667 lines (tests to integration test file).
- `server/src/capabilities.rs`: Converted to directory module (mod.rs + tests.rs).
- `core/common/src/primal_sockets.rs`: 1,067 to 691 lines (tests extracted).

#### Added (Tests)

- 55 tests for `server/graph_types.rs` (coverage 57% to 99%).
- 28 tests for `error/context.rs` (coverage 56% to 100%).
- 16 tests for `auth.rs` (coverage 65% to 99%).
- 9 tests for `capability_provider.rs` (coverage 79% to 97%).
- 10 tests for `infant_discovery/detectors.rs` (coverage 76% to 89%).
- 8 tests for `discovery_defaults.rs` (coverage 76% to 80%).
- 6 tests for `capability_discovery.rs` (coverage 69% to 81%).
- 24 tests for `config/env_overrides.rs` (coverage 41% to 83%).
- 26 tests for `config/config_utils.rs` (coverage 44% to 86%).
- 12 tests for `config/primal_capabilities.rs` (coverage 56% to 94%).
- 8 tests for `server/background.rs` (coverage 12% to 56%).
- 2 tests for `server/capabilities/mod.rs` error paths.

---

### [2026-02-10] - Hardware Evolution and Science Shader Expansion

**Impact**: 414 WGSL shaders (up from 401). User-overridable device routing. 15,400+ tests passing.

#### Added

- **Hardware routing with user override**: `Device::select_with_preference()` lets callers
  force any device regardless of what the auto-router recommends. Smart routing is the default;
  explicit choice is always honoured when hardware is available.
