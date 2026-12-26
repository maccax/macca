---
name: TryGetScriptRegistryByteByKeyPair
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetScriptRegistryByteByKeyPair

Reads a single byte by field and key pair. Returns false and leaves the output unchanged if missing.

```lua
TryGetScriptRegistryByteByKeyPair(scopeKey: integer, subKey: integer, fieldKey: Hash): (boolean, bytes[8])
```

## Parameters

- `scopeKey` (integer): High part of the composite key.
- `subKey` (integer): Signed low part added to the shifted high part.
- `fieldKey` (Hash): Key of the requested field.

## Returns

- `result` (boolean): Reads a single byte by field and key pair. Returns false and leaves the output unchanged if missing.
- `byteOut` (bytes[8]): Receives one byte on a successful lookup.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, byteOut = TryGetScriptRegistryByteByKeyPair(0, 0, fieldKey)
print(result, byteOut)
```
