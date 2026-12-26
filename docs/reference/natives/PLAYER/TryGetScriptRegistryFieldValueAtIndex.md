---
name: TryGetScriptRegistryFieldValueAtIndex
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, signedOut = TryGetScriptRegistryFieldValueAtIndex(0, fieldKey, 0)
print(result, signedOut)
```
