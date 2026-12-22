---
name: GetBinaryLogarithm
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# GetBinaryLogarithm

Returns the base-two logarithm of a positive number.

```lua
GetBinaryLogarithm(positiveValue: number): number
```

## Parameters

- `positiveValue` (number): Strictly positive real number.

## Returns

Returns the base-two logarithm of a positive number.

## Notes

Client only. Checked in game on 21/12/2026: 3 for 8.

## Example

```lua
print(GetBinaryLogarithm(1.0))
```
