---
name: TryGetScriptRegistryFieldKeyAtIndex
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryFieldKeyAtIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a field key by index. Returns false without changing the output on failure.

```lua
TryGetScriptRegistryFieldKeyAtIndex(registryKey: uint32, entryIndex: integer): (boolean, Hash)
```

## Parameters

- `registryKey` (uint32): Record key in the registry.
- `entryIndex` (integer): Zero-based index below the number of entries.

## Returns

- `result` (boolean): Reads a field key by index. Returns false without changing the output on failure.
- `fieldKeyOut` (Hash): Receives the matching field key.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryFieldKeyAtIndex(registryKey, entryIndex)
```
