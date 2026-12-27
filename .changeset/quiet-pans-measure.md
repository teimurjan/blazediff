---
"@blazediff/ssim": patch
---

`ssim()` now throws a clear `RangeError` for images smaller than its window, instead of crashing with `Invalid typed array length` or returning `NaN` or `1`.
