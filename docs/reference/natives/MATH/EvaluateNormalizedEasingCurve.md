---
name: EvaluateNormalizedEasingCurve
kind: native
category: MATH
status: stable
confidence: verified
---

# EvaluateNormalizedEasingCurve

Clamps the weight to 0-1 and evaluates the selected curve. Curve 0 returns the clamped weight unchanged. The full set of permitted indices is not known yet.

```lua
EvaluateNormalizedEasingCurve(curveIndex: uint32, fraction: number): number
```

## Parameters

- `curveIndex` (uint32): Selects an interpolation curve. The complete set of valid indices is unknown.
- `fraction` (number): Dimensionless interpolation weight. Values are clamped to 0-1.

## Returns

Single-precision number. Curve 0 returns the clamped weight unchanged.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(EvaluateNormalizedEasingCurve(0, 1.0))
```
