---
name: Log10
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# Log10

Returns the base-ten logarithm of a positive number.

```lua
Log10(positiveValue: number): number
```

## Parameters

- `positiveValue` (number): Strictly positive real number.

## Returns

The positive input's logarithm to base 10.

## Notes

Client only. Checked in game on 21/12/2026: 3 for 1000.

## Example

```lua
print(Log10(1.0))
```
