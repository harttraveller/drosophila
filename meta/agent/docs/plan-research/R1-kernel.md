# R1: Kernel internals in the reference repositories

Read-only source review of the simulation kernels under `.local/reference/`, to inform the Rust kernel. Nothing was built, run or imported. Paths are relative to `.local/reference/<repo>/`.

Evidence labels used on every claim:

- **[S]** read in source (code, test, or committed result file) by me in this pass
- **[P]** stated by the project in prose; nobody here reran it
- **[I]** my inference or arithmetic

This report does not repeat `meta/agent/docs/reference-review.md` section 5.3 or batch reports C to H. Where it restates one of their points it is because I checked the source and found more detail or a correction.

---

## 0. Corrections to the brief, and which kernels are worth reading

| Repository | What the kernel actually is | Worth reading for |
|---|---|---|
| `doomfly` | 56-line C++ lazy kernel plus a Numba dense twin, MaleCNS, Brian2 test [S] | Lazy update, sleep test, oracle test |
| `fly-wirehead` | The doomfly kernel plus adaptation, plasticity and a modulatory path (96 lines) [S] | How the lazy scheme extends; activity level under video |
| `barfly` | TypeScript, FlyWire v783, lazy "hot set" with closed-form peak test [S] | Second lazy design, group counters, growable ring |
| `xhoxe2--fly-brain` | TypeScript, float64, FlyWire v630, Brian2-verified, bit-exact active set [S] | Step order, sorted fired list, test suite |
| `drosophila-brain-mlx` | Metal kernels plus a 76-line float64 NumPy oracle [S] | Oracle, integer accumulation, coefficient pinning |
| `closed-loop-fly` | JS CPU reference plus WGSL, MaleCNS (Xenova's kernel, vendored) [S] | Counter-based RNG, integer atomics, parity result |
| `fly-brain-minecraft` | Java, multithreaded integration, target-side delay buffers, u16 counts [S] | Thread-count-independent parallel scheme, FLYB file |
| `Lulzx--fly-brain` | **C compiled to WebAssembly with `zig cc`**, not Rust. Dense Euler update, 0.5 ms [S] | Shared graph plus per-fly state block; bug record |
| `flybrain` (annel0) | Triton (CUDA) kernels with a batch axis [S] | Batch pitfalls, counter-based RNG, overflow |
| `fly-craftax` | JAX dense sparse-matvec, batch axis, Brian2 probes [S] | Brian2 test construction; why dense batching scales badly |
| `flyverse-core` | PyTorch plus optional CUDA kernels, 0.5 ms, batch axis [S] | Batch throughput numbers; golden-hash test |
| `webgpu-fly` | WGSL gather kernel plus a Rust/rayon port of the same gather [S] | What not to build; bench structure |
| `Jhongdlp--FlyBrain` | **The Rust crate is a 2D game engine, not a neural kernel.** The LIF is NumPy (`fly/red.py`) [S] | Rust determinism rules, PyO3 batched API, golden hash CI |
| `gnat`, `desktop-fly` | 668-neuron circuit, 1 ms step, not the Shiu model (`gnat/crates/gnat-sim/src/lif.rs:14-47`) [S] | Seeded invariant tests only |

All of these are single-commit snapshots (`git log` shows one commit each) [S], so there is no commit history to mine. Bug records come from notes, READMEs and comments.

---

## 1. Data layout

| Kernel | Graph | Weights | State | Refractory | Delay queue |
|---|---|---|---|---|---|
| doomfly | CSR by source; `ptr` int64[n+1], `post` int32[E] (`doom/engine.py:57`) [S] | float32 mV, sign and 0.275 folded in (`doom/prepare.py:23`) [S] | `v`, `g`, `drive`, `previous_drive` f32; `last` int64 (`engine.py:67-76`, `native.py:19-20`) [S] | int16 countdown (`engine.py:68`) [S] | dense int32[19 x n] used as 19 index lists (`engine.py:69`) [S] |
| barfly | CSR by source; `indptr` Uint32, `post` Int32 (`src/brain/engine.ts:59-62`) [S] | Int16 signed counts on disk, expanded to Float32 mV with a per-source scale (`engine.ts:134-141`) [S] | `u`, `g`, `theta` Float32 relative to rest; `last` Int32 (`:65-68`) [S] | Uint16 countdown (`:69`) [S] | 18 growable Int32Array lists, start 1,024, doubled on demand (`:127`, `:372-377`) [S] |
| xhoxe2 | CSR by source; Uint32 offsets and targets (`src/neural.ts:2-7`) [S] | Float32 signed counts, multiplied by 0.275 at delivery (`:191`) [S] | Float64 `voltage`, `current` (`:50-51`) [S] | last-spike step, `step - lastSpike < 22` (`:239-244`) [S] | 19 JS arrays of source indices (`:60-63`) [S] |
| mlx | CSR by source; int32 `row_ptr`, `destinations` ascending within a row (`src/lif/core.py:93-103`) [S] | int32 signed counts; no zero-count edge allowed (`tests/test_engines.py:63`) [S] | float32 on GPU, float64 in the oracle [S] | int countdown with per-neuron reload (`engine_ref64.py:31-34`) [S] | 18 dense boolean masks of length N (`engine_ref64.py:35`) [S] |
| closed-loop-fly | CSR by source built from a by-target file (`outgoingGraph`) [S] | unsigned counts plus per-source sign (`src/brain/brain.js:89,94`) [S] | Float32 `v`, `g` [S] | Uint32 `until` step (`brain.js:37`) [S] | 19 index lists; on GPU 19 x n ids plus atomic sizes, 12.7 MB (`docs/recon.md:142`) [S] |
| minecraft | CSR by source; int32 `rowPtr`, `postIdx`, sorted by (pre, post) (`tools/build_flyb.py:189`) [S] | u16 counts clipped to 65,535 (`build_flyb.py:188`); float scale per source (`LifNetwork.java:94-100`) [S] | float `v`, `g` [S] | int `refUntil` step (`LifNetwork.java:26`) [S] | **target-side**: dense `float[19][n]` of summed input, scattered at emit time (`:28`, `:405-424`) [S] |
| Lulzx | CSR by source; Uint32 (`src/wasm/lif.c:11`) [S] | Float32 pre-multiplied gains; sign times resource read per source (`lif.c:37`) [S] | 13 Float32 arrays per fly (`src/lifwasm.js:9`) [S] | float ms countdown [S] | int32[5 x N] index lists (`lif.c:12,35,45`) [S] |
| flybrain | CSR by source; int32 `crow`, `col` [S] | float32 [S] | f32 `[batch, n]`; refractory int8 (`bench/fly_kernels.py:98`) [S] | int8 countdown [S] | 32 slots x 16,384 ids; **entries beyond the cap are silently not stored** (`fly_kernels.py:102-104`) [S] |
| fly-craftax | BCOO matrix, rows = target [S] | float32 [S] | `(B, N)` f32; delay buffer `(18, B, N)` f32 (`flycraftax/brain.py:109-125`) [S] | int32 countdown [S] | dense [S] |

Memory, computed from the layouts above for MaleCNS (N = 166,700, E = 25,582,938) [I]:

- doomfly graph: 1.3 MB + 102 MB + 102 MB = about 206 MB. Per fly: about 18.5 MB, of which 12.7 MB is the dense ring.
- Lulzx states it directly: graph about 86 MB (thresholded), about 12 MB per fly (`docs/06-wasm-kernel.md:17-22`) [P].
- flyverse: 1,092 MiB peak at batch 64 on GPU (`docs/BATCH_SIM.md:170`) [P].
- The dense ring is the main per-fly waste. barfly's growable lists hold only fired indices; at the highest activity recorded anywhere (about 123 spikes per 0.1 ms step, see 3.2) that is under 10 KB per fly [I].

One count-width fact: the MaleCNS weight column reaches at least 2,591 contacts on one edge (`flybrain/docs/lab-notebook.md:1045-1049`, an aside about a sorted file head) [P]. int8 counts would not fit; int16 does [I].

---

## 2. Step algorithm

### 2.1 Order of operations

Three kernels were tested against Brian2 and use the same order. I read all three:

| Phase | xhoxe2 `src/neural.ts` | mlx `engine_ref64.py` | doomfly `doom/engine.py` |
|---|---|---|---|
| 1. Exact update of non-refractory cells | `:151-159` | `:40-45` | `:24-27` |
| 2. Threshold, strict `>`; record spike | `:163-168` | `:48` | `:28-32` |
| 3. Deliver spikes from 18 steps ago; **skip refractory targets** | `:181-198` | `:51-59` | `:33-42` |
| 4. External kicks to `v`, skipped if refractory | `:200-217` | `:60-62` | none (current only) |
| 5. Reset spiking cells (`v = rest`, `g = 0`), set refractory, enqueue | `:220-223` | `:65-68` | `:44-46` |

All [S]. Consequences that the code makes explicit:

- A spike at step t reaches `g` at t+18 and first moves `v` at t+19 (`fly-craftax/tests/test_oracle.py:32`) [S].
- Reset runs last, so input landing on a cell in the step it fires is erased (`neural.ts:219`; a dedicated Brian2 fixture, `check_neural_reference.py:47-54`) [S].
- A cell that fires at t is frozen for t+1 to t+21 and updates again at t+22. Kicked every step it fires every 23 steps (`fly-craftax/flycraftax/brain.py:83-96`) [P, with a test at `tests/test_brain.py:47-59`].
- Ring size is 18 if the slot is read then overwritten in the same step (mlx, barfly, fly-craftax) or 19 if write and read slots differ (doomfly, xhoxe2). Both are correct. Lulzx's Bend port got this wrong by one step: "cost 2% of the spikes and was invisible in every summary statistic" (`Lulzx--fly-brain/docs/46-cord-ir.md:98-100`) [P].

Kernels that do **not** follow this order or gate:

- barfly delivers before integrating, and adds to `g` of refractory cells (`engine.ts:310-344`, `:317-319`, `:361-363`) [S]. It was not tested against Brian2.
- minecraft adds input to `g` even while refractory (`LifNetwork.java:327`) and tests `>=` (`:333`) [S].
- Lulzx and flybrain use forward Euler for `v` (`lif.c:67-68`; `fly_kernels.py:76`) [S].

### 2.2 Exact update and coefficient form

- Everyone exact uses `v' = rest + (v - rest)*a + g*c`, `g' = g*b`, with `a = exp(-dt/20)`, `b = exp(-dt/5)`, `c = (a - b)/3` (`doom/engine.py:15-16,26`; `neural.ts:37-39`) [S].
- mlx found that the form matters at the bit level. It transcribes the coefficients Brian2 generates (`V0_TERM + (g*COUPLE_G + v*DECAY_V)`, `src/lif/core.py:50-70`) because the re-derived form gave 2,951 spikes against Brian2's 2,973 on its test subnetwork [P].
- xhoxe2 uses the plain form in float64 and still matches Brian2 on six small fixtures to 2e-10 mV (`check_neural_reference.py:169-173`) [S for the test, P for the pass].
- float32 state: per-neuron counts match Brian2 in three of four mlx configurations and one spike in 2,973 differs in the fourth; individual spike times move after 18 to 35 ms (`README.md:522-537`) [P]. fly-craftax saw the same: one spike one step late out of 6,283, caused by a value one float32 ulp under threshold (`tests/test_brain.py:140-147`) [S for the assertion].

### 2.3 External input

| Kernel | Mechanism | Refractory of driven cells |
|---|---|---|
| xhoxe2, mlx, fly-craftax, closed-loop-fly, barfly | Bernoulli per target per step, `p = rate*dt`; on a hit `v += 68.75 mV` | Zero for every listed target (`neural.ts:239-244`; `engine_ref64.py:34`; `engine.ts:371`) [S] |
| doomfly, fly-wirehead | Steady current inside the membrane equation; no Poisson | Kept [S] |
| minecraft, Lulzx, flybrain | The cell is itself a Poisson generator (forced spike) | Kept in minecraft and Lulzx; exempt in flybrain [S] |
| xhoxe2 only | Explicit `{step, index}` event list replacing the random draw (`neural.ts:15-19,200-206`) | As listed in `drives` [S] |

The explicit event list is what makes Brian2 comparison possible without matching NumPy's random stream. On the Brian2 side it is a `SpikeGeneratorGroup` with `on_pre="v += 68.75*mV"` (`check_neural_reference.py:112-119`) [S].

### 2.4 Lazy update: three different rules, with very different value

| Rule | Where | Exactness | What it buys |
|---|---|---|---|
| **Reachability**: sleep when `v <= -45 and drive <= 7 and drive + g <= 7`; on input, catch up in closed form over the elapsed steps, then apply | `doomfly/doom/kernel.cpp:15-23,37,44-45` [S] | Exact in real arithmetic (the comment at `:35-36` gives the convexity argument). Not bit-identical to stepping, because one `a^d` multiply is not d multiplies [I] | A cell sleeps the moment it cannot reach threshold unaided. No measurement of the active-set size is recorded anywhere in doomfly or fly-wirehead [S, by search] |
| **Peak test**: sleep unless the closed-form peak of the PSP from `(u, g)` exceeds threshold | `barfly/src/brain/engine.ts:297-303,396-402` [S] | Same class as doomfly. Tighter than doomfly's bound (it computes the real peak, with a log and an exp per test) [I]. State older than 30 tau_m is replaced by rest (`:52,162,256-258`), a small approximation [S] | No measured speed in the repository [S, by search] |
| **Exact rest / floating-point fixed point**: sleep only when `v == rest and g == 0`, or when one more update leaves both stored values bit-unchanged | `xhoxe2 neural.ts:224-232,252-270`; `closed-loop-fly/src/brain/brain.js:67-72` [S] | Bit-identical to dense; tested against an always-dense twin (`neural.test.ts:206-281`) [S] | **Very little once the network is active.** The test itself shows a touched cell reaches its fixed point only after about 39,000 steps (3.9 s), with `g` a subnormal (`neural.test.ts:269-276`) [S]. The 60 s benchmark was taken before this was added (`README.md:194-195`) [P] |
| **Tolerance**: sleep when `|v - rest|` and `|g|` are under 0.02 mV (minecraft) or 1e-3 / 1e-4 (Lulzx JS) | `LifNetwork.java:357-364`; `Lulzx src/lif.js:96-98` [S] | Approximate (state is snapped to rest) | 100,000 to 123,000 of about 170,000 cells stay awake under odour, wind or vision (`fly-brain-minecraft/docs/VALIDATION.md:226-236`, `docs/notes/embodied-bench.md:132-136`; `Lulzx docs/18-performance.md:11`) [P]. Lulzx dropped it from the WASM kernel |

Details of the doomfly catch-up that a port must reproduce [S]:

- Tables of `exp(-dt*d/20)` and `exp(-dt*d/5)` for d < 1,024, built with `std::exp` on every call; larger gaps call `std::exp` directly (`kernel.cpp:13-14,20`). Both are platform-libm dependent [I].
- A refractory countdown must be consumed inside the catch-up: the first `refractory - 1` elapsed steps are frozen (`:17-19`).
- Every delivered edge calls `evolve` on its target before the refractory gate (`:44-45`), so the per-edge cost is a read-modify-write of `v`, `g`, `last`, `refractory`, `drive` and a flag, not one add [I].
- **All cells are brought up to date at the end of every call** (`:55`), and every cell is scanned for a changed drive at the start of every call (`:26-28`). Both are O(N) per call, and the first makes the float trajectory depend on how the caller chunks time [I]. The oracle test passes at two cadences only to 0.002 mV (`tests/test_doom_reference.py:6,45-46`) [S].
- barfly avoids that: `potential(i)` computes a lazy cell's present value without writing it back (`engine.ts:210-218`) [S].

---

## 3. Parallelism and batching

### 3.1 Threads inside one brain

- **minecraft** is the only CPU kernel with threads inside a brain. Integration runs over contiguous chunks of the active list on up to 8 workers when at least 4,000 cells are active; each worker collects spikes in its own buffer; buffers are drained in worker order; delivery is serial on the owner thread (`LifNetwork.java:267-296`) [S]. Because chunks are contiguous and merged in order, the spike order equals the serial order for any worker count [I]. No 1-thread against 8-thread figure is recorded; the authors list serial delivery as the remaining bottleneck (`docs/FOLLOWUPS.md:30`) [P].
- **flybrain** dense PyTorch on CPU: 0.27x at 1 thread, 0.41x at 16 (`docs/benchmarks.md:31-33`) [P]. A 1.5-fold gain from 16 threads.
- **webgpu-fly** Rust with rayon over a gather: 0.45 kHz at a 1 ms step on an M2 Pro, "memory-bandwidth-bound" (`README.md:145-154`; code `tools/cpu-bench/src/main.rs:105-116`) [P].
- No project records a useful speed-up from threading one brain [S, by search].

### 3.2 Many brains

| Project | Model | Per-fly inputs? | Measured |
|---|---|---|---|
| Lulzx | One shared read-only graph in a shared `WebAssembly.Memory`, one state block and one worker per fly, up to 12 (`docs/06-wasm-kernel.md:15-25`) [S/P] | Yes | 12 flies at 0.04 to 0.06x each, with body and vision (`docs/arena-performance.md:36-38`) [P] |
| minecraft | One immutable `Connectome`, one `LifNetwork` and thread per fly, default cap 4 [S] | Yes | Not measured for several flies |
| Jhongdlp (game engine) | `Vec<Env>`, each with its own RNG; `par_iter_mut` inside `py.detach` (`engine/src/python.rs:335-373`) [S] | Yes | Acceptance floor 1 M steps/s enforced in CI (`training/env_smoke.py:3,96-99`) [S] |
| flybrain | Batch axis in state; ring entries are `b*n + src`; **one shared drive vector and Poisson mask** (`bench/fly_kernels.py:49-54,79`) [S] | No | 6.3x aggregate at batch 4, kernel without delays, RTX 3060 [P] |
| fly-craftax | `(B, N)` state, one sparse matrix, `reset_envs(state, done)` (`brain.py:145-152`) [S] | Yes (kick probabilities are `(B, N)`) | 3,817 steps/s at batch 1, 152 steps/s at batch 32 on an RTX 4090: 1.3x aggregate. "Sparse matvec is 90% of the step and gather-bound, so batching scales poorly" (`tracker.md:76`) [P] |
| flyverse | `(B, N)` tensors, one Torch generator over the whole batch [S] | Yes | 0.5 ms step, B200 GPU: 1.68 fly-seconds per wall-second at B = 1, 8.09 at B = 16; with the compass program 0.86 at B = 1, 11.68 at B = 64 (`docs/BATCH_SIM.md:141-165`) [P] |

Two batch pitfalls recorded in source:

- flyverse: "Changing B changes the draw layout", so a fly's random stream depends on how many flies share the batch (`docs/BATCH_SIM.md:29-35`) [P].
- Lulzx: every brain view is laid out at the same base of one shared memory, so two networks built in one expression exposed the same `spikeCount` array and a benchmark "was comparing a run with itself" (`docs/07-calibration.md:115-118`) [P].

### 3.3 Activity levels, which set the cost

| Source | Condition | Spikes per simulated second |
|---|---|---|
| mlx MaleCNS benchmark | 100 hubs at 150 Hz, 0.2 s | about 37,000 (7,379 in 2,000 ticks, `bench/results_malecns.json`) [S] |
| flybrain | calibrated noise, about 1 Hz mean | about 167,000 [P] |
| minecraft (edges of 5+ contacts, 0.5 ms) | bitter taste, worst case | about 0.7 M (34,000 to 38,000 per 50 ms, `docs/VALIDATION.md:233`) [P] |
| fly-wirehead (full MaleCNS, 0.1 ms) | video on photoreceptors plus 12 mV lamina bias | about 1.23 M (median 61,731 per 50 ms, `docs/validation.md:47`) [P] |

Arithmetic for the full graph at mean out-degree 153.5 [I]:

- Edge deliveries per simulated second: about 6 M (hub benchmark), 26 M (1 Hz mean), 190 M (video).
- A dense update is 166,700 x 10,000 = 1.67 billion cell-updates per simulated second whatever the activity (flybrain gives the same figure, `docs/lab-notebook.md:141-148`).
- So the dense update outweighs delivery by 9 to 280 times in operation count. Whether it outweighs it in time depends on SIMD against random-access scatter and has to be measured.
- doomfly's 0.21 to 0.66x on an M1 Pro (`docs/doom-performance-review.md:8-16,103-104`) at about 190 M deliveries per second is about 8 to 25 ns per delivered edge, single thread, scalar, with a per-edge catch-up [I]. That is slow for a scatter and is the number to beat.
- mlx's 0.86x on MaleCNS is at near-zero activity: 0.117 ms per tick is a fixed GPU dispatch floor above the 0.1 ms step (`bench/results_malecns.json`) [S]. It says nothing about a busy brain.

---

## 4. Determinism

| Topic | Evidence |
|---|---|
| Integer accumulation | mlx accumulates int32 signed counts and multiplies by 0.275 once; four engines then agree on a SHA-256 of all spike counts and on final `v`, `g` bitwise (`README.md:505-512,584-587`; `tests/test_engines.py:67-74`) [S/P]. closed-loop-fly's WGSL does the same with `atomicAdd` on i32 (`propagate-sparse.wgsl:42-46`) [S] |
| Float accumulation order | closed-loop-fly: CPU (sequential float adds) and GPU (integer sum, scaled once) agree for 30 to 36 ms, then diverge to matched statistics (`docs/phase1.md:64-76`) [P]. flybrain float atomics gave three different rates at one weight [P]. flyverse states its atomic backend "is not a bitwise-deterministic mode" (`docs/PERFORMANCE.md:36-39`) [P] |
| Sorted fired list | xhoxe2 and closed-loop-fly sort fired indices before queueing so float sums at a shared target have a fixed order (`neural.ts:171-176`; `brain.js:84`) [S]. doomfly and barfly do not: their order is active-list order, which depends on wake history and on barfly's swap-remove (`engine.ts:400`) [S]. With integer accumulation the order does not matter [I] |
| RNG, sequential | xorshift32, one stream, drawn in stimulus-list order (barfly `engine.ts:274-281`; xhoxe2 `neural.ts:278-285`; Lulzx `lif.c:27`) [S]. Results then depend on list order and on every other draw |
| RNG, counter-based | closed-loop-fly: a hash of (neuron, tick, seed), identical on CPU and GPU (`brain.js:100-103`; `docs/recon.md:102`) [S]. flybrain: `tl.rand(seed + t + 7919, offs)` and `tl.randn(seed + t, offs)` (`fly_kernels.py:62,80`) [S]. The two flybrain keys collide across steps 7,919 apart [I] |
| Side effect of tick-keyed RNG | "The start tick matters more than the backend": the same stimulus started at tick 3,000 instead of 0 is another realisation, and one settled into sustained activity while the other decayed (`closed-loop-fly/docs/phase1.md:78-83`) [P] |
| Own generator, not a crate | Jhongdlp: PCG32 in 47 lines because `rand` "can change between versions and that would break old replays" (`engine/src/rng.rs:1-29`). gnat: xoshiro128++ seeded by SplitMix64 (`crates/gnat-sim/src/rng.rs:8-46`) [S] |
| Cross-platform transcendentals | Jhongdlp uses the `libm` crate for every `sin`, `cos`, `atan2`, `exp` because platform libm "does not match between wasm and x86"; add, subtract, multiply, divide and `sqrt` are safe (`CLAUDE.md:36-39`; `engine/Cargo.toml`). CI compares the native and wasm world hash (`scripts/wasm-determinism.sh`) [S] |
| FMA | mlx first blamed FMA for a divergence and retracted it: the cause was `mx.compile` printing constants to 7 digits. A hand-written `a*b + c` **is** contracted by the Metal compiler, hence `#pragma clang fp contract(off)` (`README.md:630-643`; `engine_fused.py:41`) [P/S]. flyverse had to add an explicit `fmaf` to match Torch (`kernels/neural.cu:42-43`) [S] |
| Constants | mlx derives coefficients in float64 and casts once, in one place, so lanes cannot round separately (`core.py:73-90`) [S] |
| How small an error matters | Lulzx: two orderings of one formula differing by one ulp for 4.4% of inputs moved a 12-seed behaviour score by 0.1; "the behavioural ladder's numerical noise floor" (`docs/20-roadmap.md:336-346`) [P] |
| Tests that enforce it | mlx hash gate across engines; flyverse golden digest over every state tensor and the RNG state, hashing exact float bits (`tests/test_bit_identity.py:1-25,126`); Jhongdlp golden hash constant plus tick-by-tick trace compare (`engine/tests/determinism.rs:18-56`); fly-wirehead checkpoint-restore-replay spike hash (`tests/test_full_connectome.py`); xhoxe2 chunking invariance (`neural.test.ts:133`) [S] |

---

## 5. Graph files and build pipelines

| Project | Format | Integrity | Notes |
|---|---|---|---|
| xhoxe2 `LIF1` | `"LIF1"`, u32 N, u32 E, u32[N+1] offsets, u32[E] targets, f32[E] signed counts; ids, positions and a u16[N x 8] categorical annotation table in separate files (`docs/architecture.md:36-52`) [S] | 15 gzip chunks, SHA-256 of decompressed bytes each; `--check` re-validates every edge against the cached source | 118 MB raw, 50.3 MB gzip (FlyWire v630) [P] |
| minecraft `FLYB` v1 | `"FLYB"`, u32 version, N, E, nRetina; struct-of-arrays annotations as dictionary-coded bytes; i32 rowPtr, i32 postIdx, u16 count; whole file gzip (`tools/build_flyb.py:6-23,270-271`) [S] | Loader checks magic and version (`Connectome.java:58-64`) | Default `--min-weight 5`; neurons sorted by body id; edges sorted by (pre, post); build prints its time [S] |
| mlx pack | One `.npy` per array (`row_ptr`, `destinations`, `signed_counts` int32; `neuron_ids` int64), `manifest.json` with SHA-256 per array, source hashes and policy; `names.parquet` sidecar (`core.py:105-118`) [S] | Hash checked on load; a **separate verifier that shares no code** re-derives selection and signs (`core.py:20-22`, `verify_pack.py`) | v630 pack about 114 MB [P] |
| doomfly | `.npz` of named arrays plus `manifest.json`; source lock with URL, bytes, SHA-256 (`doom/connectome.py:52-57,100-110`) [S] | Loader validates dtype, contiguity, CSR monotonicity, bounds, finiteness (`doom/engine.py:57-65`); array hashes locked in fly-wirehead (`arrays.lock.json`) | Ids must never pass through float (`connectome.py:19-31`) |
| barfly | CSR; targets delta then LEB128 varint; counts zigzag varint; Int16 in memory (`scripts/build_data.py:121-142`) [S] | none | 135 MB source to 34 MB gzip [P] |
| webgpu-fly | `"WGFLYBRN"`, u32 version, N, E, 64-byte header, N x 32-byte neuron records, then CSR (`tools/cpu-bench/src/main.rs:20,52-60`) [S] | magic only | |
| fly-craftax | `.npz` cache named `connectome_v{N}_t{threshold}.npz` [S] | name carries loader version and threshold | |

Nobody memory-maps the graph, and nobody records build time for the full unthresholded MaleCNS graph [S, by search]. Thresholds in use: none (doomfly, mlx, flybrain), 3+ (Lulzx), 5+ (minecraft, fly-craftax, Jhongdlp).

---

## 6. Readout

- **Per-group counters in the kernel**: barfly `groupOf` Int16 per neuron and a counter per group, bumped at spike time (`engine.ts:87-88,173-179,388-389`) [S]. One group per neuron only.
- **Spike events**: barfly keeps `(neuron, step)` arrays that double when full (`engine.ts:378-387`) [S]. mlx extracts `(tick, neuron)` pairs into a 262,144-entry buffer and raises `RecordOverflow` rather than drop [P]. minecraft keeps a uniform reservoir sample of 8,192 spikes per tick (`LifNetwork.java:384-402`, draw at `:396`) [S]; note its sampler draws from the same RNG as the Poisson input, so turning the log on changes the simulation [I].
- **Per-call counts**: xhoxe2 returns a Uint16 count per neuron and therefore limits a call to 6,553.5 ms (`neural.ts:40,109,125-126`) [S].
- **Silent loss**: flybrain's ring cap (section 1) [S].
- **Whole-brain guard**: barfly resets the brain if spikes exceed 250,000 per second for 5 frames (earlier review, H).

---

## 7. Tests, validation, benchmarks

### 7.1 Brian2 comparisons, by construction

| Project | Network | Stimulus | Pass criterion |
|---|---|---|---|
| doomfly `tests/test_doom_reference.py` [S] | 4 cells, 7 edges, weights 100, 35, -20, 45, -15, 20, -10 mV; autapse on cell 0 | currents 12, 0, 18 mV on two cells for 40, 10, 40 ms | identical spike bins; `v`, `g` within 0.002 mV; both back ends; call lengths 0.1 and 10 ms |
| xhoxe2 `check_neural_reference.py` [S] | six fixtures of 2 to 3 cells, counts of +/-1000 | explicit event lists; one true `PoissonInput` at 10,000 Hz (an event every step, so no RNG) | exact counts; 2e-10 mV. Named cases: rest; delay and refractory boundary; signed convergence; outgoing lesion; same-step input erased by reset |
| fly-craftax `tests/test_brain.py:28-44` [S] | 20 cells, 60 random edges, counts 100 to 600 with 30% negative (a resting cell needs about 162 contacts from one spike) | random kick matrix, 1% per step on 10 cells | rasters identical, three seeds; asserts the network is not too quiet to be a test |
| fly-craftax, slow (`:126-147`) [S] | about 2,000 real MaleCNS cells within 2 hops of labellar taste cells | 100 Hz for 200 ms | per-neuron counts equal; over 99.9% of raster cells equal |
| mlx `validate_brian2.py`, `subnet.py:33-63` [S] | 800 cells by breadth-first search from the 4 highest out-degree hubs, every internal edge | pre-drawn spike train, 4 to 60 seeds at 150 to 1,200 Hz | float64 oracle identical to Brian2 spike by spike (up to 24,700 spikes); float32 lane within 5% |

A trap recorded twice: Brian2's `StateMonitor` defaults to recording before the update, so row t is the end of tick t-1. mlx "corrected" 22 and 18 to 23 and 19 on that basis and had to revert (`core.py:40-48`) [P]. doomfly and xhoxe2 pass `when='end'` (`test_doom_reference.py:30`; `check_neural_reference.py:121`) [S].

### 7.2 Other tests worth copying

- Lazy against dense twin with changing inputs (`doomfly/tests/test_doom.py:47-55`) [S].
- Exact active set against an always-dense reference for 43,000 steps (`xhoxe2 neural.test.ts:206`) [S].
- Chunking invariance with seeded Poisson input (`neural.test.ts:133`) [S].
- Silenced source still fires but delivers nothing; silenced cell still receives (`mlx tests/test_engines.py:174-200`) [S].
- Events sorted, unique, and consistent with counts; recording does not change the run (`:238-252`) [S].
- Invalid arrays rejected before the foreign call (`doomfly/tests/test_doom.py:88-95`) [S].
- Checkpoint, perturb, restore, replay gives the same spike hash (`fly-wirehead/tests/test_full_connectome.py`) [S].
- A golden test must also assert that the scenario exercises the code. Jhongdlp's golden fight silently stopped touching dynamic bodies until a coverage test caught it (`engine/src/golden.rs` comments; `tests/determinism.rs:82-93`) [S].
- Behavioural invariants over several fixed seeds, not one (`gnat/crates/gnat-sim/tests/simtest.rs:14`) [S].

### 7.3 Benchmark methods

- mlx: 50-tick warm-up, 2,000 ticks, best of n repeats plus spread, result JSON with device, dataset id, seed and a spike-count hash so a speed figure is tied to a result (`benchmark.py:126-150`; `bench/results_malecns.json`) [S].
- webgpu-fly: 200 warm-up steps then 10 batches of 200, 1% of cells stimulated (`tools/cpu-bench/src/main.rs:34-36`) [S].
- minecraft: per-condition table of active cells, spikes per tick, compute per tick, real-time factor (`docs/VALIDATION.md:226-236`) [P]. This is the most informative layout because it ties cost to activity.
- Eon: grid of duration (0.1, 1, 10, 100 s) by trial count (1 to 32), with setup time and simulation time in separate columns (`eonsystemspbc--fly-brain/README.md:38-66`) [P].
- mlx retracted a "213x faster than Brian2" that came from extrapolating a 200-tick run, (`README.md:174-186`) and a 5.2x that used a mistuned baseline (`README.md:608-610`) [P].

---

## 8. Foreign-function boundary

| Project | Shape | Notes |
|---|---|---|
| doomfly | `ctypes` call with 19 raw pointers into NumPy arrays that Python owns; one call per game tic (285 or 286 steps) (`doom/native.py:14,30-32`) [S] | Zero-copy both ways; all state lives in Python, so checkpointing is `np.savez`. fly-wirehead's version has 39 positional arguments (`kernel.cpp:10-19`) [S]: the signature grows with every feature. The library is refused if its source or binary hash differs from the recorded one (`native.py:9-11`) |
| Jhongdlp | PyO3 `#[pyclass] VecEnv`; `step(actions: (n,3) u8)` returns three arrays; Rust owns state; `py.detach` around a rayon loop (`python.rs:335-373`) [S] | Buffers allocated once and copied out once per call (`:376-382`). "One step per call makes FFI overhead eat the whole advantage of Rust"; quoted range 50 thousand to 1 million steps per second (`CLAUDE.md:96-101`) [P]. PyO3 is an optional feature so the core crate has one dependency (`engine/Cargo.toml`) [S] |
| xhoxe2, barfly | Worker messages; reply carries a transferable array of spiking indices; a new request is sent only when the previous one returned [S] | The graph never leaves the worker |
| Lulzx | Raw struct header at a fixed offset in shared memory, written field by field from JS (`src/lifwasm.js:55-68`) [S] | The header offsets are hand-maintained (`setBackground` writes at byte 172, `:69`) [S]; this is the layout that produced the aliasing bug in 3.2 |
| mlx | Whole stimulus pre-drawn as a `bool[T, K]` matrix; 32 ticks per GPU evaluation [S] | Cannot take input that depends on output within a chunk; the author lists a per-tick port as deliberately absent |

---

## 9. Bugs and regrets recorded by the projects

1. **Input at refractory cells accumulated** (doomfly, both back ends): 39 wrong neuron/time bins in a 4-cell, 90 ms test; fixed; build record carries `model_revision: lif-r2-refractory-write-protection` (`docs/doom-neuroscience-review.md:140-146`; `doom/build_kernel.py:16`) [P/S].
2. **Delay off by one** (Lulzx port): 2% of spikes, invisible in summaries, caught only by a bit-identity gate (`docs/46-cord-ir.md:98-100`) [P].
3. **Tick counts 23 and 19** (mlx): from misreading `StateMonitor`; reverted (`core.py:40-48`) [P].
4. **Re-derived coefficients** (mlx): 22 spikes of 2,973 different (`core.py:50-62`) [P].
5. **Shared-memory aliasing** (Lulzx): a benchmark compared a run with itself (`docs/07-calibration.md:115-118`) [P].
6. **Stale state between runs** (Lulzx): reused memory carried spike counts (`docs/07-calibration.md:114`) [P].
7. **Thread oversubscription** (doomfly): a 3-channel luminance product went from 0.49 ms to 38 ms with 10 BLAS threads next to the kernel (`docs/doom-performance-review.md:53-56`) [P]. Relevant to a thread pool running beside NumPy.
8. **Mislabelled kernel**: doomfly's native module says "Native SIMD"; the code is scalar (`doom/native.py:1`) [S].
9. **Silent spike loss** (flybrain ring cap) [S].
10. **Optimisations that lost**: spike-list compaction on Metal; a silencing mask tested in the hot path (+36%) (mlx `README.md:743-750`); lane-split scatter, CUDA graphs, bf16 state (flybrain, earlier review C); the tolerance active set (Lulzx) [P].
11. **Pending-input bookkeeping** (minecraft): the delay buffer uses "value is zero" to mean "no input", which needs an extra counter and a special case for exact cancellation (`LifNetwork.java:419-421`) [S]. A sign that a float sentinel is the wrong representation [I].
12. **Recording coupled to dynamics** (minecraft): the reservoir sampler shares the simulation RNG (`LifNetwork.java:396`) [S, consequence I].

---

## 10. Licences

| Repository | Licence | Borrowing |
|---|---|---|
| doomfly, barfly, drosophila-brain-mlx, fly-brain-minecraft, flybrain, fly-craftax, flyverse-core, Lulzx--fly-brain, webgpu-fly, closed-loop-fly, Jhongdlp--FlyBrain, gnat, desktop-fly | MIT (`LICENSE` in each) [S] | Ideas and code with attribution |
| fly-wirehead | No top-level licence file; `licenses/` holds an upstream MIT text and `THIRD_PARTY.md` [S] | Ideas only; it is the doomfly kernel, which is MIT |
| xhoxe2--fly-brain | No licence file [S] | Ideas only. Do not copy code or test fixtures verbatim |
| eonsystemspbc--fly-brain | GPL v2 (`LICENSE`) [S] | Methods only |
| closed-loop-fly `vendor/fruit-fly-simulation` (Xenova) | Directory is empty in this clone [S] | Unknown; read through closed-loop-fly's MIT copy of `brain.js` only |

Data licences are separate from code (barfly's brain data is CC BY-NC; MaleCNS is CC BY).

---

## 11. Recommendations for our Rust kernel

Each choice names its evidence. Items marked **experiment** are in 11.8.

### 11.1 Shared graph (immutable, one per process)

- CSR by source, targets ascending within a row, neurons in ascending body-id order. Evidence: every fast kernel (section 1); sorted rows in mlx and minecraft make the file canonical and hashable.
- `row_ptr: u32[N+1]`, `target: u32[E]`, `count: i16[E]` signed by the source's transmitter. About 154 MB for the full graph [I]. Evidence: integer counts in mlx, barfly, minecraft; maximum count at least 2,591, so not i8.
- Drop zero-sign edges at build time (mlx asserts none remain).
- Gains are not baked into the file. A model supplies a fixed-point integer gain per source neuron, so excitatory, inhibitory and per-class gains stay available (barfly `setWeights`, minecraft `preScale`) without giving up integer sums [I].
- Share with `Arc`; flies never write to it (Lulzx, minecraft).

### 11.2 Per-fly state

- `v: f32`, `g: f32`. Evidence: every CPU kernel except xhoxe2; float32 matches Brian2 counts and differs only in single-step spike timing after about 20 ms (2.2).
- Refractory as "frozen until step" (u32), not a countdown. Evidence: xhoxe2, minecraft, closed-loop-fly; doomfly's countdown forces special handling inside catch-up (`kernel.cpp:17-19`).
- Per-neuron refractory length (22 or 0) as a small per-fly array, so "driven cells are exempt" is a property of that fly's input mapping (mlx `rfc_reload`).
- Input accumulator `acc: i32` per neuron plus a touched list.
- Delay ring: 18 or 19 growable `Vec<u32>` of fired indices that keep their capacity. Evidence: barfly; avoids doomfly's 12.7 MB and flybrain's silent cap.
- Expected size about 2 to 3 MB per fly [I], small enough for a few hundred flies and for one fly's hot state to sit in a core's cache.

### 11.3 Step order

Exactly the table in 2.1: update, strict threshold, deliver with refractory gate, external kicks with refractory gate, reset and enqueue. With integer accumulation the delivery phase becomes: add `count * gain[source]` into `acc[target]`; after all sources, for each touched target that is not refractory, `g += acc * scale` once.

- Evidence for the order: three Brian2-tested kernels.
- Evidence that accumulate-then-scale still matches Brian2: mlx's float64 oracle does exactly this (`engine_ref64.py:55-59`) and matches spike for spike.
- Consequence: the result is independent of the order of the fired list and of the active list, so no sort is needed and delivery could later be split across threads [I].

### 11.4 Lazy update

- Ship two modes behind one flag: **dense** (every cell every step; the reference) and **lazy** (doomfly's reachability test and closed-form catch-up).
- Do not use the bit-exact fixed-point rule (useless when active) or a tolerance rule (approximate and ineffective): 2.4.
- Never materialise all state at a call boundary; give readouts a non-mutating accessor (barfly `potential`). Keep driven and current-injected cells permanently hot. Then results cannot depend on how `advance` is chunked [I].
- Build catch-up tables from pinned f64 constants by IEEE multiplication only, and handle long gaps by multiplying table entries, so no platform `exp` is called at run time. Evidence: Jhongdlp's rule; doomfly's `std::exp` is the counter-example.
- Lazy and dense will not be bit-identical to each other. Each is deterministic on its own. Compare them by spike counts on small graphs (as doomfly does) and by statistics on the full graph.

### 11.5 Random numbers

- Counter-based: a pure function of (fly seed, stream id, neuron, step), compared as an integer against a precomputed threshold. Evidence: closed-loop-fly; removes dependence on draw order, batch size and thread count.
- Separate stream ids for Poisson input, noise and anything else (flybrain's overlapping keys).
- Write the generator in the crate; do not depend on `rand` (Jhongdlp).
- Recording must never draw from the simulation's stream (minecraft).
- Provide an explicit event-list input beside the random one (xhoxe2), for Brian2 tests and for replay.
- Document that a stimulus started at a different step is a different realisation (closed-loop-fly).

### 11.6 Many flies and the Python boundary

- One fly is single-threaded. A population is `Vec<FlyState>` over one `Arc<Graph>`, advanced with one thread per fly inside one GIL-released call. Evidence: Jhongdlp `VecEnv`; Lulzx and minecraft per-fly state; no project shows a gain from threading one brain (3.1); dense batch axes on GPU scale poorly and share inputs (3.2).
- A fly's seed is its own, never derived from its position in the batch (flyverse's regret). Jhongdlp derives per-environment seeds from a base seed and index, which is fine only if the index is the fly's identity.
- One call per tick for the whole population: inputs as flat arrays (fly, group, value), outputs as one `(flies, groups)` count array copied out once. Per-neuron arrays only on request.
- Rust owns the state; expose checkpoint and restore as bytes (doomfly, fly-wirehead save the ring too).
- Keep PyO3 behind a feature so the kernel crate tests without Python (Jhongdlp).
- Use typed methods and a builder, not a growing positional signature (fly-wirehead's 39 pointers).
- Cap or pin BLAS threads when a rayon pool is active (doomfly bug 7).

### 11.7 Graph file

- One little-endian file: magic, format version, header (N, E, section offsets, build-policy hash), 64-byte-aligned sections so it can be memory-mapped, SHA-256 per section. Evidence: `LIF1`, `FLYB`, `WGFLYBRN` headers; mlx and xhoxe2 hashing. Memory-mapping is my addition; nobody does it.
- A manifest recording source file URLs, sizes and SHA-256, node and edge policy, sign policy, minimum-contact threshold and the count of edges each filter removed (mlx checks its filter accounting is exhaustive; doomfly's "loss-accounted import").
- Annotations travel as a sidecar table in the same row order, plus `u64` body ids in the main file (mlx `names.parquet`; xhoxe2 categorical table).
- A verifier that re-derives the graph from the raw tables through separate code (mlx).
- Validate on load: monotonic offsets, target bounds, no zero counts (doomfly, xhoxe2 `validateNetwork`).

### 11.8 Test suite

1. Float64 dense oracle in Python, about 80 lines, in the order of 2.1 (mlx `engine_ref64.py`).
2. Brian2 fixtures, run offline and stored as golden files: xhoxe2's six named cases, doomfly's 4-cell autapse network at two call lengths, fly-craftax's random 20-cell network over three seeds. Use `when='end'` monitors.
3. A connected real subgraph of 800 to 2,000 cells (mlx breadth-first from hubs, or fly-craftax 2 hops from taste cells): oracle against Brian2 spike for spike; f32 kernel against oracle by per-neuron counts.
4. Kernel properties: dense against lazy; chunking invariance; same seed gives the same hash at 1, 2 and N threads and for any batch composition; checkpoint-restore-replay hash; recording on and off give the same hash; silencing semantics; ring never drops.
5. A golden hash over all state and counts for a fixed scenario, with a coverage assertion that the scenario fires, inhibits, hits refractory cells and wakes sleeping ones (Jhongdlp, flyverse).
6. Cross-platform: the same golden hash on macOS arm64 and Linux x86-64 in CI (Jhongdlp's native-against-wasm check).
7. Whole-network statistics from review section 5.4 (Shiu result files).

### 11.9 Benchmark suite

- Fixed conditions spanning activity: silent; sparse sugar drive; the mlx hub drive; a visual drive near fly-wirehead's 1.2 M spikes per second.
- Report, per condition: spikes per simulated second, edges delivered, mean active-set size, wall time per simulated second, and a result hash (mlx, minecraft table).
- Warm-up, then several repeats, report best and spread; simulate at least 1 s after a 2 to 3 s settle (flybrain found the first second is a transient).
- Population throughput: fly-seconds per wall-second at 1, 2, 4, ... threads, to find where shared memory bandwidth stops the scaling.

### 11.10 Open choices that need an experiment

1. **Dense SIMD against lazy** under each benchmark condition. Operation counts favour lazy by 9 to 280 times (3.3); per-operation cost favours dense. No reference measures the reachability rule's active-set size.
2. **Per-edge cost of lazy delivery.** doomfly implies 8 to 25 ns. Test an array-of-structs record (`v`, `g`, frozen-until, last-updated in 16 bytes) against separate arrays.
3. **Edge encoding**: `u32` target plus `i16` count against one packed `u32` (18-bit target, 14-bit signed count). Needs the true maximum count from our own files first.
4. **Peak test (barfly) against bound test (doomfly)** for the sleep decision: tighter against cheaper.
5. **Population scaling** with one thread per fly on the target machines: at what fly count does the 154 MB shared graph saturate memory bandwidth?
6. **f32 against f64 state** for population statistics on MaleCNS over 10 s, since only single-step timing differences are documented.
7. **Fixed-point gain resolution**: how many fractional bits before per-class gains are indistinguishable from float gains in spike counts.
8. **Whether Poisson exemption from refractoriness should be per fly and static, or follow the current rate** (xhoxe2 does both in one program).
