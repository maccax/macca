---
name: TryGetScriptRegistryByteByKey
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryByteByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryByteByKey(lookupKey, fieldKey)
```
