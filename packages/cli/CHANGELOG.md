# @blazediff/cli

## 6.0.7

### Patch Changes

- Updated dependencies [154c53c]
- Updated dependencies [1e6ea41]
- Updated dependencies [7c8d653]
  - @blazediff/core@2.0.4
  - @blazediff/interpret-native@7.1.4
  - @blazediff/core-native@8.1.3
  - @blazediff/core-wasm@8.1.3

## 6.0.6

### Patch Changes

- Updated dependencies [6899cee]
- Updated dependencies [1d1d574]
  - @blazediff/ssim@2.0.1
  - @blazediff/gmsd@2.0.1
  - @blazediff/interpret-native@7.1.3

## 6.0.5

### Patch Changes

- @blazediff/core-native@8.1.3
- @blazediff/core-wasm@8.1.3
- @blazediff/interpret-native@7.1.2

## 6.0.4

### Patch Changes

- Updated dependencies [816aa4d]
  - @blazediff/core@2.0.3
  - @blazediff/core-native@8.1.2
  - @blazediff/core-wasm@8.1.2

## 6.0.3

### Patch Changes

- Updated dependencies [8cd83a7]
- Updated dependencies [1fe3553]
  - @blazediff/core@2.0.2
  - @blazediff/core-native@8.1.1
  - @blazediff/core-wasm@8.1.1

## 6.0.2

### Patch Changes

- @blazediff/core-native@8.1.0
- @blazediff/core-wasm@8.1.0
- @blazediff/interpret-native@7.1.1

## 6.0.1

### Patch Changes

- Updated dependencies [0d8bbac]
- Updated dependencies [0d8bbac]
- Updated dependencies [0d8bbac]
  - @blazediff/core@2.0.1
  - @blazediff/core-native@8.0.0
  - @blazediff/core-wasm@8.0.0
  - @blazediff/interpret-native@7.1.0

## 6.0.0

### Major Changes

- 74b2769: One diff API across JS, wasm, native, Rust, Python and both CLIs. `diff(a, b, options)` takes `{ data, width, height }` images and returns a result object: `{ kind: "compared", count, percentage, identical, window? }`, or `{ kind: "dimension-mismatch", a, b }` instead of a throw. Options use the same names everywhere: `threshold`, `antialiasing`, `metric`, `mask`, `window`, `output` and `render`. Anti-aliasing detection is on by default on every surface. `metric` is `"yiq"` or `"oklab"`. `render` holds `alpha`, `diffColor`, `diffColorAlt`, `aaColor` and `background`. `metric: "oklab"`, `mask` and `window` give the same counts and diff images as pixelmatch 8.0.0, and `window` also reports where the busiest window is. `@blazediff/core/pixelmatch` is a drop-in pixelmatch 8 replacement. `core-native` `compare()` becomes `diff()`, takes raw RGBA images besides paths and encoded bytes, and reports `kind: "io-error"` instead of `file-not-exists`. Native, Python and the native CLI now detect anti-aliasing by default. The matcher groups method options under `diff`, `ssim` and `gmsd`, and `core-native` accepts in-memory images. The UI and React difference modes take `antialiasing` instead of `includeAA`. `ssim`, `msssim`, `hitchhikersSSIM` and `gmsd` take images and an options object and return a result object. Default YIQ counts and diff images are unchanged for the same effective options. The `blazediff-interpret` Rust crate takes the new `DiffOptions`. Its JS, Python and wasm options do not change. See the migration guide at https://blazediff.dev/docs/migrating.

### Patch Changes

- Updated dependencies [74b2769]
  - @blazediff/core@2.0.0
  - @blazediff/core-native@7.0.0
  - @blazediff/ssim@2.0.0
  - @blazediff/gmsd@2.0.0
  - @blazediff/interpret-native@7.0.0
  - @blazediff/core-wasm@7.0.0

## 5.0.5

### Patch Changes

- Updated dependencies [e9d5472]
  - @blazediff/core-native@6.0.2
  - @blazediff/interpret-native@6.4.1
  - @blazediff/core-wasm@6.0.2

## 5.0.4

### Patch Changes

- Updated dependencies [544b45e]
  - @blazediff/interpret-native@6.4.0

## 5.0.3

### Patch Changes

- @blazediff/core-native@6.0.1
- @blazediff/core-wasm@6.0.1
- @blazediff/interpret-native@6.3.0

## 5.0.2

### Patch Changes

- Updated dependencies [5b9f7f8]
  - @blazediff/interpret-native@6.2.0

## 5.0.1

### Patch Changes

- Updated dependencies [2d09fea]
  - @blazediff/interpret-native@6.1.0

## 5.0.0

### Major Changes

- 85f66f5: Interpretation moves to `@blazediff/interpret-native`, and the SSIM metrics to
  `@blazediff/ssim-native`.

  **Breaking.** `interpret()` is gone from `core-native` and `core-wasm`, along
  with the `interpret` option on `compare()`/`diff()`, the `InterpretResult`,
  `ChangeRegion`, `BoundingBox` and `DiffResult` types, the `interpretRgba` wasm
  export, and the Python `interpret_images`. The CLI drops `core-native
--interpret` for a `blazediff-cli interpret` command, which adds a `--source`
  choice of how regions are located: a pixel diff, or an SSIM map.

### Patch Changes

- Updated dependencies [85f66f5]
  - @blazediff/core-native@6.0.0
  - @blazediff/core-wasm@6.0.0
  - @blazediff/interpret-native@6.0.0

## 4.0.5

### Patch Changes

- Updated dependencies [7a377ed]
- Updated dependencies [7a377ed]
  - @blazediff/core-native@5.4.0
  - @blazediff/core-wasm@5.4.0
  - @blazediff/core@1.10.0

## 4.0.4

### Patch Changes

- Updated dependencies [548266e]
  - @blazediff/core-native@5.3.0
  - @blazediff/core-wasm@5.3.0

## 4.0.3

### Patch Changes

- Updated dependencies [44a5292]
- Updated dependencies [44a5292]
  - @blazediff/core-native@5.2.0
  - @blazediff/core-wasm@5.2.0

## 4.0.2

### Patch Changes

- Updated dependencies [723e24c]
- Updated dependencies [27841f8]
  - @blazediff/core-wasm@5.1.0
  - @blazediff/core-native@5.1.0

## 4.0.1

### Patch Changes

- Updated dependencies [87cf7cc]
  - @blazediff/core@1.9.3

## 4.0.0

### Major Changes

- fc369d6: Drop the HTML diff output format. Removes `--output-format` from `blazediff-cli`, `outputFormat` from `@blazediff/core-native`'s `BlazeDiffOptions` and `@blazediff/matcher`'s `MatcherOptions`, and the embedded `html_report` module from the rust crate. The interpret report is now produced by `@blazediff/agent`'s review webapp instead of being inlined into the diff path. README docs for `bun`/`jest`/`vitest` are synced to match.

### Patch Changes

- Updated dependencies [fc369d6]
  - @blazediff/core-native@5.0.0
  - @blazediff/core-wasm@5.0.0

## 3.2.4

### Patch Changes

- Updated dependencies [351c995]
  - @blazediff/core-native@4.3.4
  - @blazediff/core-wasm@4.3.4

## 3.2.3

### Patch Changes

- Updated dependencies [f0c3b78]
- Updated dependencies [f0c3b78]
  - @blazediff/core@1.9.2
  - @blazediff/core-wasm@4.3.3
  - @blazediff/core-native@4.3.3

## 3.2.2

### Patch Changes

- Updated dependencies [4dc5244]
  - @blazediff/core-native@4.3.2
  - @blazediff/core-wasm@4.3.1

## 3.2.1

### Patch Changes

- Updated dependencies [442d1ee]
  - @blazediff/core-native@4.3.1
  - @blazediff/core-wasm@4.3.0

## 3.2.0

### Minor Changes

- 345e842: Add core-wasm support to Rust

### Patch Changes

- Updated dependencies [345e842]
  - @blazediff/core-native@4.3.0
  - @blazediff/core-wasm@4.3.0

## 3.1.2

### Patch Changes

- Updated dependencies [81086bd]
  - @blazediff/core-native@4.2.0

## 3.1.1

### Patch Changes

- Updated dependencies [ad45341]
  - @blazediff/codec-pngjs@4.0.0
  - @blazediff/codec-sharp@4.0.0
  - @blazediff/gmsd@1.7.1
  - @blazediff/ssim@1.7.1

## 3.1.0

### Minor Changes

- a77d845: Add interpret option to inspect and report visual changes using heuristic

### Patch Changes

- Updated dependencies [a77d845]
  - @blazediff/core-native@4.1.0

## 3.0.0

### Major Changes

- 707ad86: Rename transformer cli arg to codec, add jsquash png

## 2.1.4

### Patch Changes

- Updated dependencies [e6638e3]
  - @blazediff/codec-pngjs@3.0.0
  - @blazediff/codec-sharp@3.0.0
  - @blazediff/core-native@4.0.0
  - @blazediff/gmsd@1.7.1
  - @blazediff/ssim@1.7.1

## 2.1.3

### Patch Changes

- Updated dependencies [d1ceb10]
  - @blazediff/bin@3.5.0

## 2.1.2

### Patch Changes

- @blazediff/bin@3.4.0

## 2.1.1

### Patch Changes

- Updated dependencies [771607c]
  - @blazediff/bin@3.3.0

## 2.1.0

### Minor Changes

- db69eff: Remove fail on layout option from bin because we have layout check in the diff function anyway

### Patch Changes

- Updated dependencies [db69eff]
  - @blazediff/bin@3.2.0

## 2.0.5

### Patch Changes

- 116df46: Remove unused colorSpace option
- 7166ff6: Remove duplicated .d.mts type declaration files
- Updated dependencies [7166ff6]
  - @blazediff/core@1.9.1
  - @blazediff/bin@3.1.1
  - @blazediff/gmsd@1.7.1
  - @blazediff/pngjs-transformer@2.1.1
  - @blazediff/sharp-transformer@2.0.1
  - @blazediff/ssim@1.7.1

## 2.0.4

### Patch Changes

- Updated dependencies [9d6d1c5]
  - @blazediff/pngjs-transformer@2.1.0
  - @blazediff/gmsd@1.7.0
  - @blazediff/ssim@1.7.0

## 2.0.3

### Patch Changes

- Updated dependencies [a0fc05f]
  - @blazediff/core@1.9.0

## 2.0.2

### Patch Changes

- Updated dependencies [f3ff5dc]
- Updated dependencies [f3ff5dc]
  - @blazediff/bin@3.1.0

## 2.0.1

### Patch Changes

- Updated dependencies [40ab514]
  - @blazediff/bin@3.0.0

## 2.0.0

### Major Changes

- 8c5b92d: Make bin default cli option

  - Rename diff to core

### Patch Changes

- Updated dependencies [8c5b92d]
  - @blazediff/bin@2.1.0

## 1.8.0

### Patch Changes

- Updated dependencies [499b4d3]
  - @blazediff/core@1.8.0

## 1.7.0

### Patch Changes

- Updated dependencies [a06efeb]
- Updated dependencies [a06efeb]
  - @blazediff/pngjs-transformer@2.0.0
  - @blazediff/sharp-transformer@2.0.0
  - @blazediff/core@1.7.0
  - @blazediff/gmsd@1.7.0
  - @blazediff/ssim@1.7.0

## 1.6.0

### Minor Changes

- 7a1bbbe: Add SSIM support

### Patch Changes

- @blazediff/core@1.6.0
- @blazediff/gmsd@1.6.0
- @blazediff/ssim@1.6.0
- @blazediff/pngjs-transformer@1.6.0
- @blazediff/sharp-transformer@1.6.0

## 1.5.0

### Minor Changes

- 967eb66: Add GMSD perceptual comparison option
- 967eb66: Remove @blazediff/types to keep zero deps

### Patch Changes

- Updated dependencies [967eb66]
  - @blazediff/pngjs-transformer@1.5.0
  - @blazediff/sharp-transformer@1.5.0
  - @blazediff/core@1.5.0
  - @blazediff/gmsd@1.5.0

## 1.4.1

### Patch Changes

- Updated dependencies [90cb795]
- Updated dependencies [61003dd]
  - @blazediff/pngjs-transformer@1.4.1
  - @blazediff/sharp-transformer@1.4.1
  - @blazediff/types@1.4.1
  - @blazediff/core@1.4.1

## 1.4.0

### Patch Changes

- Updated dependencies [5719109]
  - @blazediff/core@1.4.0
  - @blazediff/types@1.4.0
  - @blazediff/pngjs-transformer@1.4.0
  - @blazediff/sharp-transformer@1.4.0

## 1.3.0

### Patch Changes

- Updated dependencies [24d135a]
  - @blazediff/core@1.3.0
  - @blazediff/types@1.3.0
  - @blazediff/pngjs-transformer@1.3.0
  - @blazediff/sharp-transformer@1.3.0

## 1.2.0

### Patch Changes

- Updated dependencies [630dd96]
  - @blazediff/core@1.2.0
  - @blazediff/types@1.2.0
  - @blazediff/pngjs-transformer@1.2.0
  - @blazediff/sharp-transformer@1.2.0

## 1.1.0

### Patch Changes

- Updated dependencies [4bab346]
  - @blazediff/core@1.1.0
  - @blazediff/types@1.1.0
  - @blazediff/pngjs-transformer@1.1.0
  - @blazediff/sharp-transformer@1.1.0

## 1.0.0

### Patch Changes

- Updated dependencies [ba6eb13]
- Updated dependencies [ba6eb13]
  - @blazediff/types@1.0.0
  - @blazediff/core@1.0.0
  - @blazediff/pngjs-transformer@1.0.0
  - @blazediff/sharp-transformer@1.0.0

## 0.7.2

### Patch Changes

- df3029a: Update READMEs on NPM
- Updated dependencies [df3029a]
  - @blazediff/core@0.7.2
  - @blazediff/pngjs-transformer@0.7.2
  - @blazediff/sharp-transformer@0.7.2
  - @blazediff/types@0.7.2

## 0.7.1

### Patch Changes

- Updated dependencies [f61a7ca]
  - @blazediff/core@0.7.1
  - @blazediff/types@0.7.1
  - @blazediff/pngjs-transformer@0.7.1
  - @blazediff/sharp-transformer@0.7.1

## 0.7.0

### Minor Changes

- 1917cc9: Ensure types are listed in the dependencies

### Patch Changes

- Updated dependencies [1917cc9]
  - @blazediff/pngjs-transformer@0.7.0
  - @blazediff/sharp-transformer@0.7.0
  - @blazediff/core@0.7.0
  - @blazediff/types@0.7.0

## 0.6.0

### Minor Changes

- faec744: Write to output in exportable binary

### Patch Changes

- @blazediff/core@0.6.0
- @blazediff/pngjs-transformer@0.6.0
- @blazediff/sharp-transformer@0.6.0

## 0.5.0

### Minor Changes

- b9e10a7: Remove YCbCr in favor of one color space performance

### Patch Changes

- Updated dependencies [b9e10a7]
  - @blazediff/core@0.5.0
  - @blazediff/pngjs-transformer@0.5.0
  - @blazediff/sharp-transformer@0.5.0

## 0.4.0

### Minor Changes

- 8a82cd6: Add yiq color delta option to be compatible with pixelmatch

### Patch Changes

- Updated dependencies [8a82cd6]
  - @blazediff/core@0.4.0
  - @blazediff/pngjs-transformer@0.4.0
  - @blazediff/sharp-transformer@0.4.0

## 0.3.0

### Patch Changes

- Updated dependencies [a6673c8]
  - @blazediff/core@0.3.0
  - @blazediff/pngjs-transformer@0.3.0
  - @blazediff/sharp-transformer@0.3.0

## 0.2.0

### Patch Changes

- Updated dependencies [82ad5fb]
  - @blazediff/core@0.2.0
  - @blazediff/pngjs-transformer@0.2.0
  - @blazediff/sharp-transformer@0.2.0

## 0.1.0

### Minor Changes

- 845d2a8: Rename compareImages to blazeDiffBin

### Patch Changes

- @blazediff/core@0.1.0
- @blazediff/pngjs-transformer@0.1.0
- @blazediff/sharp-transformer@0.1.0
