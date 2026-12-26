---
name: RequestOutfitVariantByKey
kind: native
category: PED
status: experimental
confidence: strong
---

# RequestOutfitVariantByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Starts an asynchronous appearance request from a key and a variant and returns the task handle.

```lua
RequestOutfitVariantByKey(mode: uint32, key: Hash, variant: integer, enabled: boolean, context: int64, taskToken: integer): int64
```

## Parameters

- `mode` (uint32): Processing mode, zero or one.
- `key` (Hash): Outfit key to look up.
- `variant` (integer): Requested outfit variant.
- `enabled` (boolean): True requests the enabled state and false the disabled state.
- `context` (int64): 64-bit word. Its role or range is not known yet.
- `taskToken` (integer): Token for the task type in the active program.

## Returns

A value of type int64.

## Notes

Requires an active game script with the matching task token and task completion handling.
