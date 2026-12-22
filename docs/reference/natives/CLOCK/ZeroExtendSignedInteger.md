---
name: ZeroExtendSignedInteger
kind: native
category: CLOCK
status: stable
confidence: verified
---

# ZeroExtendSignedInteger

Keeps the low 32 bits of the signed integer and fills the upper 32 bits with zeros.

```lua
ZeroExtendSignedInteger(signedValue: integer): int64
```

## Parameters

- `signedValue` (integer): Signed 32-bit integer whose bits are preserved.

## Returns

Keeps the low 32 bits of the signed integer and fills the upper 32 bits with zeros.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ZeroExtendSignedInteger(0))
```
