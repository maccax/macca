---
name: SubtractIntInPlace
kind: native
category: CAM
status: experimental
confidence: verified
---

# SubtractIntInPlace

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Subtracts an integer from the supplied value and stores the result in place.

```lua
SubtractIntInPlace(value: integer, amount: integer): integer
```

## Parameters

- `value` (integer): Value to read and replace.
- `amount` (integer): Integer to subtract.

## Returns

Subtracts an integer from the supplied value and stores the result in place.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SubtractIntInPlace(value, amount)
```
