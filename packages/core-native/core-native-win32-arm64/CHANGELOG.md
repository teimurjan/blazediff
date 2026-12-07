# @blazediff/core-native-win32-arm64

## 8.1.3

## 8.1.2

## 8.1.1

## 8.1.0

## 8.0.0

## 7.0.0

## 6.0.2

## 6.0.1

## 6.0.0

## 5.4.0

## 5.3.0

## 5.2.0

## 5.1.0

## 5.0.0

## 4.3.4

## 4.3.3

### Patch Changes

- f0c3b78: Optimize image decoding, output image generation

## 4.3.2

### Patch Changes

- 4dc5244: Clean up unsafe blocks

## 4.3.1

## 4.3.0

### Minor Changes

- 345e842: Add core-wasm support to Rust

## 4.2.0

## 4.1.0

### Minor Changes

- a77d845: Add interpret option to inspect and report visual changes using heuristic

## 4.0.0

### Major Changes

- e6638e3: Rename bin and bin-_ to core-native-_, _-transformer to codec-_ for consistency

## 3.5.0

### Minor Changes

- d1ceb10: Add QOI format support

## 3.4.0

### Minor Changes

- 9cafd0c: Performance optimizations achieving ~63% faster diffs vs ODiff (weighted average):

  - Add optimized grayscale fill with f32 math, loop unrolling (4 pixels/iteration), and constant hoisting
  - Fix memory leak in PNG encoding (proper `libc::free` after `spng_get_png_buffer`)

## 3.3.0

### Minor Changes

- 771607c: Fix outdated napi binaries

## 3.2.0

### Minor Changes

- db69eff: Remove fail on layout option from bin because we have layout check in the diff function anyway

## 3.1.1

## 3.1.0

### Minor Changes

- f3ff5dc: Include N-API bindings to avoid spawning processes

## 3.0.0
