# @blazediff/rust-ssim

## 6.2.3

### Patch Changes

- 4adb5a1: Share the SSIM option parsing and dispatch between the N-API and Python bindings.

## 6.2.2

### Patch Changes

- 963c6e7: Enforce buffer bounds before every unsafe kernel, so safe callers can no longer read or write out of bounds.

  - `decode_jpeg` no longer overflows its output buffer on very large JPEG headers, and `save_jpeg` rejects `data` that does not match `width` and `height`.
  - `diff`, `diff_rgba` and the N-API binding reject dimensions whose byte length overflows `usize`.
  - `output::fill_block_gray_optimized` panics on a rect outside the buffers.
  - `ssim` rejects planes whose `samples` length is not `width * height`.
  - `extract_change_mask` panics on a short buffer, and `interpret` rejects a `ChangeSource::Diff` output of the wrong size.
  - PNG decode returns `Overflow` instead of writing past its buffer on 32-bit targets.
  - Breaking: `Image::new_uninit` is now `unsafe fn`. Its bytes start uninitialized, so the caller must write every byte before reading any. `rgba_len` is new.

## 6.2.1

### Patch Changes

- b3f298a: Rebuild against the trimmed `blazediff-shared` and `blazediff` dependencies.

## 6.2.0

## 6.1.1

## 6.1.0

### Minor Changes

- 322aeab: Ship `blazediff-ssim` and `blazediff-interpret` to PyPI. Python could only pixel-diff: the SSIM family and the region classifier reached Node through `@blazediff/ssim-native` and `@blazediff/interpret-native` and Rust through their crates, but had no wheel. Both crates gain a `python` Cargo feature and a `src/python.rs` ported one-for-one from their `napi.rs` — `compare` / `compare_buffers` / `compare_rgba` / `render_map` / `metrics` for ssim, `interpret_images` / `interpret_buffers` / `interpret_ssim` / `interpret_regions` for interpret — with the nested N-API option objects flattened into keyword arguments and `InterpretResult` crossing as a dict via `pythonize`.

  The release path stopped hardcoding one distribution: `sync-pyproject-version.js`, `publish-pypi.js`, `publish-pypi.yml` (now taking a `package` input), `build-artifacts.yml` and `release-artifacts-check.yml` all run over three `{crate, wheels dir, version}` entries, each gated on its own family's flag rather than on `core`. The maturin cross/zig/xwin matrix moved to `crates/scripts/build-maturin.sh` behind per-crate shims, mirroring `build-napi.sh`, and gained `--no-sync` so a host build can't overwrite a committed six-platform set.

  Nothing in CI imported a built wheel before, so a broken `#[pymodule]` would have shipped. `test.yml` now runs `cargo check --features python` for all three crates and `pnpm test:python`, which builds each wheel for the host and runs a pytest suite against the installed module.

## 6.0.0
