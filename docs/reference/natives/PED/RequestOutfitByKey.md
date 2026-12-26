---
name: RequestOutfitByKey
kind: native
category: PED
status: experimental
confidence: strong
---

# RequestOutfitByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks for an outfit by its key alone, without choosing a variant (RequestOutfitVariantByKey does), and returns the task handle.

```lua
RequestOutfitByKey(mode: uint32, key: Hash, enabled: boolean, context: int64, taskToken: integer): int64
```

## Parameters

- `mode` (uint32): Processing mode, zero or one.
- `key` (Hash): Outfit key to look up.
- `enabled` (boolean): True requests the enabled state and false the disabled state.
- `context` (int64): 64-bit word. Its role or range is not known yet.
- `taskToken` (integer): Token for the task type in the active program.

## Returns

A value of type int64.

## Notes

Requires an active game script with the matching task token and task completion handling.
