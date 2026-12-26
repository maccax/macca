---
name: TryGetScriptRegistryBlockByKeyPair
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryBlockByKeyPair

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryBlockByKeyPair(scopeKey, subKey, fieldKey)
```
