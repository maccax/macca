---
name: TryGetScriptRegistryLongValueAtIndex
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryLongValueAtIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads an eight-byte record value by index. An invalid index leaves the output unchanged and returns false.

```lua
TryGetScriptRegistryLongValueAtIndex(registryKey: uint32, entryIndex: integer): (boolean, int64)
```

## Parameters

- `registryKey` (uint32): Record key in the registry.
- `entryIndex` (integer): Zero-based index below the number of entries.

## Returns

- `result` (boolean): Reads an eight-byte record value by index. An invalid index leaves the output unchanged and returns false.
- `longOut` (int64): Receives eight bytes on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryLongValueAtIndex(registryKey, entryIndex)
```
