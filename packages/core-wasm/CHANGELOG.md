# @blazediff/core-wasm

## 8.1.3

## 8.1.2

### Patch Changes

- Updated dependencies [816aa4d]
  - @blazediff/contract@1.0.1

## 8.1.1

### Patch Changes

- 8cd83a7: Move the shared diff API (types, `BlazeDiffError`, argument checks, `windowSide`) to the new `@blazediff/contract` package. `@blazediff/core` re-exports all of it unchanged. `@blazediff/core-native` and `@blazediff/core-wasm` now depend on `@blazediff/contract` instead of `@blazediff/core`, so a change to the JS engine no longer releases them.

## 8.1.0

## 8.0.0

### Patch Changes

- 0d8bbac: Faster default YIQ diff in the Rust core. The diff now scans each row of blocks in pixel-row order, then draws that band while it is still in the CPU cache. The N-API binding reads raw RGBA inputs in place and draws into the caller's output buffer, so it no longer copies them. If two images are byte-identical and no output is requested, `@blazediff/core-wasm` in Node returns early through `Buffer.compare`. On a 3598x16384 page screenshot, a count-only native `diff` takes 11 ms instead of 38 ms. With a diff image it is also about 3.5x faster, and in wasm it is about 2.4x faster. An identical 4K pair takes about 2.4 ms on both. Counts and output bytes do not change.
- Updated dependencies [0d8bbac]
  - @blazediff/core@2.0.1

## 7.0.0

### Patch Changes

- Updated dependencies [74b2769]
  - @blazediff/core@2.0.0

## 6.0.2

## 6.0.1

## 6.0.0

### Major Changes

- 85f66f5: Interpretation moves to `@blazediff/interpret-native`, and the SSIM metrics to
  `@blazediff/ssim-native`.

  **Breaking.** `interpret()` is gone from `core-native` and `core-wasm`, along
  with the `interpret` option on `compare()`/`diff()`, the `InterpretResult`,
  `ChangeRegion`, `BoundingBox` and `DiffResult` types, the `interpretRgba` wasm
  export, and the Python `interpret_images`. The CLI drops `core-native
--interpret` for a `blazediff-cli interpret` command, which adds a `--source`
  choice of how regions are located: a pixel diff, or an SSIM map.

## 5.4.0

### Minor Changes

- 7a377ed: Fix alpha blending to match `@blazediff/core`; 27-41% faster diff kernel

  **Diff counts change for images with an alpha channel.** Semi-transparent pixels
  were blended against white instead of the `FORMULA.md` checkerboard
  (`fixtures/pixelmatch/5`: 256 native vs 208 JS). Opaque images are unaffected, so
  most baselines will not move. A cross-engine parity suite now covers every fixture.

  Kernel: integer rejection before the YIQ float pipeline, one-branch skips over
  unchanged 16px runs, vectorized background writes, and no double buffer copy on
  wasm. Also fixes an out-of-bounds read in the AA sibling check that segfaulted on
  4K pairs with `-a -t 0`, and x86 background pixels rounding where scalar and NEON
  truncate.

## 5.3.0

## 5.2.0

### Minor Changes

- 44a5292: Allow WebAssembly `diff` to return interpretation and diff output from one pass, and make native combined comparison write its requested output.
- 44a5292: Add `diffColorAlt` for coloring darkening differences in native and WebAssembly diff output.

## 5.1.0

### Minor Changes

- 723e24c: Add `interpret` to the WebAssembly build.

  `@blazediff/core-wasm` now exports `interpret(a, b, width, height, options?)`, the
  semantic diff analysis that was previously native-only - it classifies each change
  region (addition, deletion, shift, color change, …) with a position and severity.
  It runs over pre-decoded RGBA buffers and returns the same shape as
  `@blazediff/core-native`, so you can analyze image differences in the browser, a
  Worker, or any edge runtime.

## 5.0.0

## 4.3.4

## 4.3.3

### Patch Changes

- f0c3b78: Optimize image decoding, output image generation

## 4.3.1

### Patch Changes

- 4dc5244: Clean up unsafe blocks

## 4.3.0

### Minor Changes

- 345e842: Add core-wasm support to Rust
