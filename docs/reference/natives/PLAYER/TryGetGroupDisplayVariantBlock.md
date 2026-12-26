---
name: TryGetGroupDisplayVariantBlock
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetGroupDisplayVariantBlock

Copies 32 bytes of group display data for a variant. Clears the output on failure.

```lua
TryGetGroupDisplayVariantBlock(displayKey: uint32, variant: uint32): (boolean, bytes[32])
```

## Parameters

- `displayKey` (uint32): Group display key.
- `variant` (uint32): One-byte variant code, zero for the base record.

## Returns

- `result` (boolean): Copies 32 bytes of group display data for a variant. Clears the output on failure.
- `dataOut` (bytes[32]): 32-byte output buffer.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, dataOut = TryGetGroupDisplayVariantBlock(0, 0)
print(result, dataOut)
```
