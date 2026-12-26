---
name: RemapValueByCurve
kind: native
category: OBJECT
status: experimental
confidence: verified
---

# RemapValueByCurve

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Maps a value from one range to another along a curve. The fraction is clamped before and after applying the curve.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RemapValueByCurve(curveIndex, inputValue, inputMin, inputMax, outputMin, outputMax)
```
