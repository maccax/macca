---
name: TryGetGroupDisplayVariantBlock
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetGroupDisplayVariantBlock

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- displayKey: group display key
-- variant: one-byte variant code, zero for the base record
print(TryGetGroupDisplayVariantBlock(displayKey, variant))
```
