---
name: SubtractIntInPlace
kind: native
category: CAM
status: stable
confidence: verified
---

# SubtractIntInPlace

Subtracts an integer from the supplied value and stores the result in place.

```lua
SubtractIntInPlace(value: integer, amount: integer): integer
```

## Parameters

- `value` (integer): Value to read and replace.
- `amount` (integer): Integer to subtract.

## Returns

The supplied value minus the integer, stored in place.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SubtractIntInPlace(0, 0))
```
