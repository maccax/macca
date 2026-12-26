---
name: TryGetScriptRegistryAlignedBlockByKey
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetScriptRegistryAlignedBlockByKey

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, alignedOut = TryGetScriptRegistryAlignedBlockByKey(0, fieldKey)
print(result, alignedOut)
```
