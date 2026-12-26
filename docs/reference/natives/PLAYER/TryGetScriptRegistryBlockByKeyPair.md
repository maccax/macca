---
name: TryGetScriptRegistryBlockByKeyPair
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetScriptRegistryBlockByKeyPair

Reads a sixteen-byte block by field and key pair. Returns false and leaves the output unchanged if missing.

```lua
TryGetScriptRegistryBlockByKeyPair(scopeKey: integer, subKey: integer, fieldKey: Hash): (boolean, bytes[16])
```

## Parameters

- `scopeKey` (integer): High part of the composite key.
- `subKey` (integer): Signed low part added to the shifted high part.
- `fieldKey` (Hash): Key of the requested field.

## Returns

- `result` (boolean): Reads a sixteen-byte block by field and key pair. Returns false and leaves the output unchanged if missing.
- `dataOut` (bytes[16]): Receives all sixteen bytes of the matching value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, dataOut = TryGetScriptRegistryBlockByKeyPair(0, 0, fieldKey)
print(result, dataOut)
```
