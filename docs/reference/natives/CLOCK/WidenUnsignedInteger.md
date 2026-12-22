---
name: WidenUnsignedInteger
kind: native
category: CLOCK
status: stable
confidence: verified
---

# WidenUnsignedInteger

Widens an unsigned 32-bit integer to 64 bits without changing its value.

```lua
WidenUnsignedInteger(unsignedValue: uint32): int64
```

## Parameters

- `unsignedValue` (uint32): Unsigned 32-bit integer to convert.

## Returns

Widens an unsigned 32-bit integer to 64 bits without changing its value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(WidenUnsignedInteger(0))
```
