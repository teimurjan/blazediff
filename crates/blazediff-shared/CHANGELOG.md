# @blazediff/rust-shared

## 8.0.0

### Major Changes

- 963c6e7: Enforce buffer bounds before every unsafe kernel, so safe callers can no longer read or write out of bounds.

  - `decode_jpeg` no longer overflows its output buffer on very large JPEG headers, and `save_jpeg` rejects `data` that does not match `width` and `height`.
  - `diff`, `diff_rgba` and the N-API binding reject dimensions whose byte length overflows `usize`.
  - `output::fill_block_gray_optimized` panics on a rect outside the buffers.
  - `ssim` rejects planes whose `samples` length is not `width * height`.
  - `extract_change_mask` panics on a short buffer, and `interpret` rejects a `ChangeSource::Diff` output of the wrong size.
  - PNG decode returns `Overflow` instead of writing past its buffer on 32-bit targets.
  - Breaking: `Image::new_uninit` is now `unsafe fn`. Its bytes start uninitialized, so the caller must write every byte before reading any. `rgba_len` is new.

## 7.0.1

### Patch Changes

- 3e511fc: Add `diff_rgba` and `ImageView`, so Rust callers can diff RGBA8 bytes they already hold without copying them into an `Image`. Examples are a framebuffer readback or a memory-mapped file. Counts and output bytes are the same as `diff`. With `default-features = false`, `blazediff` now depends only on `blazediff-shared`, `bytemuck` and `serde`. `napi-build` is a build-dependency of the `napi` feature only, `serde_json` belongs to the `cli` feature, and the unused `base64` and `pkg-config` are gone. `blazediff-shared` pulls in `cc` and `cmake` only with the `spng` or `codecs` feature.

## 7.0.0

### Major Changes

- 0d8bbac: Breaking: `encode_png` takes `blazediff_png` compression levels. The Rust `encode_png(image, level)` now accepts levels 0 to 12 and returns an `ImageError::Png` for a negative level or a level over 12. Before, spng took -1 as the zlib default and 0 to 9 as zlib levels. If you passed -1, pass 6 for the old default. The same level number can now give a different speed and file size. The N-API and Python bindings take an unsigned level, so a negative level was never possible there.

## 6.0.0
