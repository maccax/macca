---
name: Unnamed_13791
kind: native
category: MATH
status: experimental
confidence: strong
---

# Unnamed_13791

Interpolates between the endpoints using the selected curve. The input and the resulting weight are clamped to 0 to 1. Curve 0 gives linear interpolation.

```lua
Unnamed_13791(curveIndex: uint32, fraction: number, startValue: number, endValue: number): number
```

## Parameters

- `curveIndex` (uint32): Selects an interpolation curve. The complete set of valid indices is unknown. Observed values (22).
- `fraction` (number): Dimensionless interpolation weight. Values are clamped to 0 to 1.
- `startValue` (number): Start of the interpolation, in the same units as the end value. Observed values (0.001, 1.0).
- `endValue` (number): End of the interpolation, in the same units as the start value.

## Returns

Single-precision number. Curve 0 gives linear interpolation.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_13791` is a placeholder. An idea? Open an issue.
