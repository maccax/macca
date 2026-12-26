---
name: TryGetScriptRegistryByteByKey
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetScriptRegistryByteByKey

Reads a single byte by field and single key. Returns false and leaves the output unchanged if missing.

```lua
TryGetScriptRegistryByteByKey(lookupKey: integer, fieldKey: Hash): (boolean, bytes[8])
```

## Parameters

- `lookupKey` (integer): Integer lookup key for the entry.
- `fieldKey` (Hash): Key of the requested field.

## Returns

- `result` (boolean): Reads a single byte by field and single key. Returns false and leaves the output unchanged if missing.
- `byteOut` (bytes[8]): Receives one byte on a successful lookup.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, byteOut = TryGetScriptRegistryByteByKey(0, fieldKey)
print(result, byteOut)
```
