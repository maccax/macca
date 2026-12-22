---
name: TryGetScriptRegistryFieldValueAtIndex
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetScriptRegistryFieldValueAtIndex

Reads a word from the primary field list by index. Returns false and preserves the output on failure.

```lua
TryGetScriptRegistryFieldValueAtIndex(registryKey: uint32, fieldKey: Hash, entryIndex: integer): (boolean, integer)
```

## Parameters

- `registryKey` (uint32): Record key in the registry.
- `fieldKey` (Hash): Key of the requested field.
- `entryIndex` (integer): Zero-based index below the number of entries.

## Returns

- `result` (boolean): Reads a word from the primary field list by index. Returns false and preserves the output on failure.
- `signedOut` (integer): Receives the 32-bit integer on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetScriptRegistryFieldValueAtIndex(registryKey, fieldKey, entryIndex)
```
