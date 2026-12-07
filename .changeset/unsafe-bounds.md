---
"@blazediff/rust-shared": major
"@blazediff/rust": patch
"@blazediff/rust-ssim": patch
"@blazediff/rust-interpret": patch
"@blazediff/rust-png": patch
---

Enforce buffer bounds before every unsafe kernel, so safe callers can no longer read or write out of bounds.

- `decode_jpeg` no longer overflows its output buffer on very large JPEG headers, and `save_jpeg` rejects `data` that does not match `width` and `height`.
- `diff`, `diff_rgba` and the N-API binding reject dimensions whose byte length overflows `usize`.
- `output::fill_block_gray_optimized` panics on a rect outside the buffers.
- `ssim` rejects planes whose `samples` length is not `width * height`.
- `extract_change_mask` panics on a short buffer, and `interpret` rejects a `ChangeSource::Diff` output of the wrong size.
- PNG decode returns `Overflow` instead of writing past its buffer on 32-bit targets.
- Breaking: `Image::new_uninit` is now `unsafe fn`. Its bytes start uninitialized, so the caller must write every byte before reading any. `rgba_len` is new.
