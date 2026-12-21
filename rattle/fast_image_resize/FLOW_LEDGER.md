# `fast_image_resize` — `rattle-dsp-flow` Ledger

## Stage 1: Oracle Freeze
- **Upstream**: `Cykooz/fast_image_resize` v6.2.0 (`e1e579831465b98a2e0e0b3835556a3bd1c2f97a`), `upstream/` untouched.
- **Upstream tests**: `13 passed, 0 failed, 0 ignored` (`cargo test --lib --release`).
- **Oracle driver**: `dsp_flow/fast_image_resize/oracle/driver/` (`rustc 1.100.1 --release`, `CpuExtensions::None`, `use_alpha(false)`).
- **Contracts**:
  - `U8` / `U8x4` (`Normalizer16`, vertical-first then horizontal): **Regime A (`0 LSB` bit-exact `u8`)**.
  - `U16` (`Normalizer32`, horizontal-first then vertical): **Regime A (`0 LSB` bit-exact `u16`)**.
  - `F32` (`f64` accumulation, horizontal-first then vertical): **Regime B (`0 ULP` bit-exact `f32`, 0 NaN/Inf)**.
- **Determinism & SHA-256**: 2 independent runs diffed cleanly (`0` diffs); 16 binary files (`7` inputs, `9` goldens) verified in `oracle/sha256sums.txt`.

## Stage 2: Pure-Rust GEDK Port + Baseline Snapshot
- **Crate**: `dsp_flow/fast_image_resize/gedk_app/` (`fast_image_resize_gedk`, zero crates.io deps beyond `gedk = { path = "/home/offlineartisan/.t3/projects/gedk/crates/gedk", default-features = false }`, `[features] default = []; rattle = []`).
- **Tests**: `4 passed, 0 failed` (`cargo test --offline --release`, `0` warnings in `fast_image_resize_gedk`).
  - All 9 frozen goldens verified at exact **0 LSB / 0 ULP** (`0` non-finite).
- **Untouched baseline snapshot**: `gedk_app/orig_snapshot/dsp.rs` (exact copy of Stage 2 `src/dsp.rs`).
- **Pinned CPU-0 baseline (`taskset -c 0 ... bench_baseline`, median of 11×20)**:
  - `rgba_down_lanczos3` (`256x192 -> 113x85`): `1127.13 us`
  - `rgba_up_catmull` (`64x48 -> 150x110`): `363.54 us`
  - `gray_u8_lanczos3` (`256x192 -> 96x72`): `260.85 us`
  - `gray_u16_catmull` (`192x128 -> 80x60`): `85.20 us`
  - `gray_f32_lanczos3` (`192x128 -> 80x60`): `122.87 us`
  - `end_to_end_sum`: `1959.59 us`

## Stages 3–6: Proved Rattle Kernels, Optimization, FFI Wiring & Pure-Rust Backport
- **Proved Rattle Crates (`prototypes/fast_image_resize/`, `#![total]`, `proved = True`, `0` axioms / `0` forbidden tokens, `0` `dup_scan.py` hits):**
  - `//fast_image_resize/base:fast_image_resize_base` (`fast_image_resize_base_test`): all 7 polyphase kernels + `row_offset`, `plan_entry`, `mac_i32_scalar`, `clip_u8_scalar`, `mac_i64_scalar`, `clip_u16_scalar`, `mac_f64_scalar`.
  - `//fast_image_resize/opt:fast_image_resize_opt` (`fast_image_resize_opt_test`): lane-exact AVX2 SIMD proofs (`mac_u8_i32x8`/`i32x4`, `clip_u8_i32x8`/`i32x4`, `mac_u16_i64x4`, `clip_u16_i64x4`, non-FMA `mac_f64x4`) across all 7 kernels (`0` `ud2`, `0` `vfmadd`, `0` `call`, `%ymm` counts `5–181`).
  - `//fast_image_resize:fast_image_resize_bridge` + `libfast_image_resize_rattle.so` (`rattle_join(o3 = True, whole_program = True)`, `-fuse-ld=bfd`, explicit `(ptr, len)` C ABI).
- **Planted-Bug Rejections:** `3/3` rejected (`base::clip_u8_scalar` `255->254`, `opt::mac_u8_i32x8` `+->-`, `opt::mac_f64x4` `+->-`), restored and re-proved.
- **Stage 5 & 6 Parity & Backport (`dsp_flow/fast_image_resize/gedk_app/`):**
  - `FAST_IMAGE_RESIZE_RATTLE=rust|base|opt|all` verified at exact `0 LSB` / `0 ULP` across all 9 goldens (`4/4` tests pass, `0` warnings in `fast_image_resize_gedk`, `0` `unsafe` in `src/dsp.rs`).
  - Bucket-A pure-Rust backport: row-major chunked vertical passes (`32/8` wide `u8`, `16/4` wide `u16`, `8/4` wide exact-order `f64`) and 4-row batched horizontal passes.
- **15-Round Pinned CPU-0 3-Way Benchmark (`dsp_flow/fast_image_resize/bench/{run_3way.py,timings.csv,run.json}`, seed `20261221`):**
  - `rgba_down_lanczos3`: `818.33` → `198.12` (**`4.13×`**) → `182.82` µs (**`4.48×`**, `102.5%` capture)
  - `rgba_up_catmull`: `224.43` → `63.95` (**`3.51×`**) → `57.54` µs (**`3.90×`**, `104.0%` capture)
  - `gray_u8_lanczos3`: `243.92` → `89.31` (**`2.73×`**) → `110.64` µs (**`2.20×`**, `86.2%` capture)
  - `gray_u16_catmull`: `82.25` → `40.25` (**`2.04×`**) → `54.65` µs (**`1.51×`**, `65.7%` capture)
  - `gray_f32_lanczos3`: `126.25` → `83.06` (**`1.52×`**) → `76.06` µs (**`1.66×`**, `116.2%` capture)
  - **`end_to_end_sum`**: `1495.48` → `476.40` (**`3.14×`**) → `482.10` µs (**`3.10×`**, `99.4%` capture)
- **Verification Gate:** `./dsp_flow/fast_image_resize/check` → exit `0` (`ALL FAST_IMAGE_RESIZE CHECKS PASSED`).
