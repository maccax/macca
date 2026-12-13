---
name: Unnamed_13762
kind: native
category: MATH
status: experimental
confidence: probable
---

# Unnamed_13762

Clamps the weight to 0 to 1 and evaluates the selected curve. Curve 0 returns the clamped weight unchanged. The full set of permitted indices is unresolved.

```lua
Unnamed_13762(curveIndex: uint32, fraction: number): number
```

## Parameters

- `curveIndex` (uint32): Selects an interpolation curve. The complete set of valid indices is unknown.
- `fraction` (number): Dimensionless interpolation weight. Values are clamped to 0 to 1.

## Returns

Single-precision number. Curve 0 returns the clamped weight unchanged.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_13762` is a placeholder. An idea? Open an issue.
