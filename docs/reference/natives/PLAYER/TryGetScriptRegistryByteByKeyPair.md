---
name: TryGetScriptRegistryByteByKeyPair
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryByteByKeyPair

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryByteByKeyPair(scopeKey, subKey, fieldKey)
```
