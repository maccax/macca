---
name: RemapValueByCurve
kind: native
category: OBJECT
status: stable
confidence: verified
---

# RemapValueByCurve

Maps a value from one range to another along a curve. The fraction is clamped before and after applying the curve.

```lua
RemapValueByCurve(curveIndex: integer, inputValue: number, inputMin: number, inputMax: number, outputMin: number, outputMax: number): number
```

## Parameters

- `curveIndex` (integer): Curve index from 0 through 41. Zero selects a straight line.
- `inputValue` (number): Value to convert.
- `inputMin` (number): Lower end of the input range.
- `inputMax` (number): Upper end, strictly above the lower end.
- `outputMin` (number): Result at the start of the curve.
- `outputMax` (number): Result at the end of the curve.

## Returns

The value in the destination range, with the fraction clamped before and after applying the curve.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RemapValueByCurve(0, 1.0, 1.0, 1.0, 1.0, 1.0))
```
