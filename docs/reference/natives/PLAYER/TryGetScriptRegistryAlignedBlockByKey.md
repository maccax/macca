---
name: TryGetScriptRegistryAlignedBlockByKey
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryAlignedBlockByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads an aligned sixteen-byte block by field and single key. Returns false and leaves the output unchanged if missing.

```lua
TryGetScriptRegistryAlignedBlockByKey(lookupKey: integer, fieldKey: Hash): (boolean, bytes[16])
```

## Parameters

- `lookupKey` (integer): Integer lookup key for the entry.
- `fieldKey` (Hash): Key of the requested field.

## Returns

- `result` (boolean): Reads an aligned sixteen-byte block by field and single key. Returns false and leaves the output unchanged if missing.
- `alignedOut` (bytes[16]): Receives sixteen bytes in a sixteen-byte aligned buffer.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryAlignedBlockByKey(lookupKey, fieldKey)
```
