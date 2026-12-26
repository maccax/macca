---
name: TryGetScriptRegistryAlignedBlockByKeyPair
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetScriptRegistryAlignedBlockByKeyPair

Reads an aligned sixteen-byte block by field and key pair. Returns false and leaves the output unchanged if missing.

```lua
TryGetScriptRegistryAlignedBlockByKeyPair(scopeKey: integer, subKey: integer, fieldKey: Hash): (boolean, bytes[16])
```

## Parameters

- `scopeKey` (integer): High part of the composite key.
- `subKey` (integer): Signed low part added to the shifted high part.
- `fieldKey` (Hash): Key of the requested field.

## Returns

- `result` (boolean): Reads an aligned sixteen-byte block by field and key pair. Returns false and leaves the output unchanged if missing.
- `alignedOut` (bytes[16]): Receives sixteen bytes in a sixteen-byte aligned buffer.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, alignedOut = TryGetScriptRegistryAlignedBlockByKeyPair(0, 0, fieldKey)
print(result, alignedOut)
```
