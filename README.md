<div align="center">

<a href="https://blazediff.dev">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/teimurjan/blazediff/main/assets/logo-dark.png">
    <img alt="Logo'" src="https://raw.githubusercontent.com/teimurjan/blazediff/main/assets/logo-bright.png">
  </picture>
</a>

------

[![JS OS Awards 2026](https://img.shields.io/badge/JS%20OS%20Awards%202026%20Nominee-f1dd3f?style=for-the-badge)](https://osawards.com/javascript/)
[![Best of JS](https://img.shields.io/badge/Best_of_JS-%23ffa057?style=for-the-badge)](https://bestofjs.org/projects/blazediff)

[![NPM](https://img.shields.io/badge/npm-%40blazediff-%23ea2039?style=for-the-badge&labelColor=%23555555)](https://www.npmjs.com/org/blazediff)
[![JSR](https://img.shields.io/badge/JSR-%40blazediff-f7df1e?style=for-the-badge&logo=jsr&labelColor=%23083344)](https://jsr.io/@blazediff)
[![NPM Downloads](https://img.shields.io/npm/dy/%40blazediff%2Fcore?style=for-the-badge&color=%23b4a0ff)](https://www.npmjs.com/blazediff/core)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=for-the-badge)](https://opensource.org/licenses/MIT)
[![Ask DeepWiki](https://img.shields.io/badge/Ask-DeepWiki-blue?style=for-the-badge)](https://deepwiki.com/teimurjan/blazediff)

</div>

**BlazeDiff** is a high-performance diff ecosystem. Originally built in JavaScript as a pixel-perfect image comparison library that's now about 7x faster than [pixelmatch](https://github.com/mapbox/pixelmatch). Now, BlazeDiff has evolved into a comprehensive suite of blazing-fast diff tools including image comparison, image diff analysis deterministically + agent-in-the-loop verdict, object diffing, perceptual quality metrics, framework-agnostic UI renderers, and React components for visualizing differences.

## Available Packages

### Core Libraries
- **[@blazediff/core-native](./packages/core-native/core-native#readme)** - The fastest single-threaded image diff in the world (Rust + SIMD, 5.1-5.9x faster than odiff on 4K images)
- **[@blazediff/core-wasm](./packages/core-wasm#readme)** - WebAssembly build of the same Rust algorithm (wasm32 + v128 SIMD, about 6.8x faster than pixelmatch). For browsers, edge runtimes, and any wasm host.
- **[@blazediff/core](./packages/core#readme)** - Pixel-perfect image comparison (about 7x faster than pixelmatch)
- **[@blazediff/interpret-native](./packages/interpret-native/interpret-native#readme)** - Native Rust structured interpretation of a diff: what changed in each region, where, and how much - not just which pixels differ
- **[@blazediff/interpret-wasm](./packages/interpret-wasm#readme)** - WebAssembly build of the same interpretation for browsers, edge runtimes, and any wasm host
- **[@blazediff/object](./packages/object#readme)** - High-performance object diffing with detailed change tracking
- **[@blazediff/ssim](./packages/ssim#readme)** - SSIM, MS-SSIM, and Hitchhiker's SSIM for perceptual quality assessment
- **[@blazediff/ssim-native](./packages/ssim-native/ssim-native#readme)** - Native Rust build of the same metrics plus perceptual SSIM (~15x faster than the JS port; ~4x for Hitchhiker's)
- **[@blazediff/gmsd](./packages/gmsd#readme)** - Gradient Magnitude Similarity Deviation metric
- **[@blazediff/milo-native](./packages/milo-native/milo-native#readme)** - Native Rust MILO (Çoğalan et al. 2025), a learned perceptual metric that models visual masking. The authors' weights embedded, PyTorch parity, no PyTorch
- **[@blazediff/milo-wasm](./packages/milo-wasm#readme)** - WebAssembly build of the same metric for browsers, edge runtimes, and any wasm host
- **[@blazediff/codec-png-native](./packages/codec-png-native/codec-png-native#readme)** - The `blazediff-png` Rust PNG codec for Node.js through N-API: spng-parity decode, libdeflate encode
- **[@blazediff/codec-png-wasm](./packages/codec-png-wasm#readme)** - WebAssembly build of the same codec for browsers, edge runtimes, and any wasm host

### Rust Crates
- **[blazediff](https://crates.io/crates/blazediff)** - The Rust crate powering `@blazediff/core-native`: block-based image diffing with SIMD ([source](./crates/blazediff#readme))
- **[blazediff-png](https://crates.io/crates/blazediff-png)** - From-scratch PNG codec in Rust, single-threaded and SIMD-first, with byte-exact decode parity to libspng and faster on every fixture. Powers `@blazediff/codec-png-native` and `@blazediff/codec-png-wasm` ([source](./crates/blazediff-png#readme))
- **[blazediff-ssim](https://crates.io/crates/blazediff-ssim)** - SSIM, MS-SSIM and Hitchhiker's SSIM in Rust, dependency-free and SIMD-vectorised, held to the reference MATLAB scripts through Octave ([source](./crates/blazediff-ssim#readme))
- **[blazediff-interpret](https://crates.io/crates/blazediff-interpret)** - Structured region analysis for image diffs: classify what changed, not just where. Powers `@blazediff/interpret-native` ([source](./crates/blazediff-interpret#readme))
- **[blazediff-milo](https://crates.io/crates/blazediff-milo)** - MILO perceptual quality metric as a std-only SIMD CNN, multi-threaded, held to the authors' PyTorch outputs by test. Powers `@blazediff/milo-native` and `@blazediff/milo-wasm` ([source](./crates/blazediff-milo#readme))

### Python Packages
- **[blazediff](https://pypi.org/project/blazediff/)** - Python bindings (via maturin) for the Rust diff core ([source](./crates/blazediff#readme))
- **[blazediff-ssim](https://pypi.org/project/blazediff-ssim/)** - Python bindings for the SSIM family, imported as `blazediff_ssim` ([source](./crates/blazediff-ssim#readme))
- **[blazediff-interpret](https://pypi.org/project/blazediff-interpret/)** - Python bindings for the region classifier, imported as `blazediff_interpret` ([source](./crates/blazediff-interpret#readme))

### Command Line Tools
- **[@blazediff/cli](./packages/cli#readme)** - JS CLI with multiple algorithms (diff, GMSD, SSIM, MS-SSIM, Hitchhiker's SSIM)
- **[@blazediff/agent](./packages/agent#readme)** - Agentic visual regression. Auto-discovers routes, captures deterministic screenshots, and hands ambiguous diffs back to your coding agent (Claude Code, Cursor, Codex) to judge.

### UI Components
- **[@blazediff/react](./packages/react#readme)** - React components for diff visualization
- **[@blazediff/ui](./packages/ui#readme)** - Headless engine + framework-agnostic renderer for image-diff UIs

## Quick Links

- **[Documentation](https://blazediff.dev/docs)** - Complete API reference and guides
- **[Examples](https://blazediff.dev/examples)** - Interactive demos and code samples
- **[Benchmarks](./BENCHMARKS.md)** - Performance comparisons and metrics

## Installation

BlazeDiff packages are dual-published. Install from whichever registry fits your runtime.

```sh
# Node / Bun via npm
npm install @blazediff/core
bun i @blazediff/core

# Deno / Bun via JSR
deno add jsr:@blazediff/core
bunx jsr add @blazediff/core

# Rust via Cargo
cargo add blazediff

# Python via pip
pip install blazediff blazediff-ssim blazediff-interpret
```

Every package above is available on both registries **except** the test-runner adapters (`@blazediff/vitest`, `@blazediff/jest`, `@blazediff/bun`) and the UI libraries (`@blazediff/ui`, `@blazediff/react`), which remain NPM-only - the adapters augment each runner's `Matchers` types and the UI packages have browser-DOM and React type surfaces that JSR's publish-time slow-types check doesn't allow. Native-binary sub-packages under `@blazediff/core-native-*`, `@blazediff/ssim-native-*`, `@blazediff/interpret-native-*`, `@blazediff/milo-native-*` and `@blazediff/codec-png-native-*` are also NPM-only; Deno consumers resolve them transparently via `npm:` specifiers declared inside the parent package.

## Performance

BlazeDiff delivers significant performance improvements across all components:

- **Native (Rust)**: 5.1-5.9x faster than odiff on 4K images (6.8-7.5x with the in-house PNG codec, `BLAZEDIFF_PNG_ENABLED=1`)
- **WASM**: about 6.8x faster than pixelmatch in total time, 5-10x on 4K (browser, edge, any wasm host)
- **Image Pixel-by-Pixel (JS)**: about 7x faster than pixelmatch in total time (about 4x when it also writes a diff image)
- **SSIM (JS)**: ~30% faster than ssim.js, ~75% faster with Hitchhiker's SSIM
- **SSIM (Rust)**: ~15x faster again than the JS port (~4x for Hitchhiker's SSIM), from the same decoded buffers
- **Object Diff**: ~7% faster than microdiff on average (up to 94% on identical arrays)

**[View Detailed Benchmarks](./BENCHMARKS.md)** - Complete performance data, test methodology, and hardware specifications.

## Contributing

Contributions are welcome! Please see the [Contributing Guide](CONTRIBUTING.md) for details.

## License

MIT License - see [LICENSE](LICENSE) file for details.

### Algorithm Licenses

The `@blazediff/ssim` and `@blazediff/gmsd` packages implement perceptual quality metrics based on published research. See the [licenses](./licenses) folder for detailed attribution and licensing information:

- **[SSIM](./licenses/SSIM.md)** - Zhou Wang et al., IEEE 2004
- **[MS-SSIM](./licenses/MS-SSIM.md)** - Zhou Wang et al., Asilomar 2003
- **[Hitchhiker's SSIM](./licenses/HITCHHIKERS-SSIM.md)** - Venkataramanan et al., IEEE Access 2021

## Acknowledgments

- Image diffing built on the excellent [pixelmatch](https://github.com/mapbox/pixelmatch) algorithm
- SSIM and MS-SSIM based on groundbreaking research by Zhou Wang, Alan C. Bovik, and colleagues
- Hitchhiker's SSIM based on research by Venkataramanan, Wu, Bovik, Katsavounidis, and Shahid
- GMSD based on research by Xue, Zhang, Mou, and Bovik

---

**Built for high-performance difference detection across images and data structures**
