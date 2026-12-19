---
name: InterpolateByCurve
kind: native
category: MATH
status: stable
confidence: strong
---

# InterpolateByCurve

Interpolates between the endpoints using the selected curve. The input and the resulting weight are clamped to 0-1. Curve 0 gives linear interpolation.

```lua
InterpolateByCurve(curveIndex: uint32, fraction: number, startValue: number, endValue: number): number
```

## Parameters

- `curveIndex` (uint32): Selects an interpolation curve. The complete set of valid indices is unknown.
- `fraction` (number): Dimensionless interpolation weight. Values are clamped to 0-1.
- `startValue` (number): Start of the interpolation, in the same units as the end value.
- `endValue` (number): End of the interpolation, in the same units as the start value.

## Returns

Single-precision number. Curve 0 gives linear interpolation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. curveIndex goes from 0 to 41. Beyond that, nothing happens.

## Example

```lua
print(InterpolateByCurve(0, 1.0, 1.0, 1.0))
```
