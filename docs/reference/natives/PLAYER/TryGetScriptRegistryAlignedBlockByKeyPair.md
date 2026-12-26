---
name: TryGetScriptRegistryAlignedBlockByKeyPair
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryAlignedBlockByKeyPair

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryAlignedBlockByKeyPair(scopeKey, subKey, fieldKey)
```
