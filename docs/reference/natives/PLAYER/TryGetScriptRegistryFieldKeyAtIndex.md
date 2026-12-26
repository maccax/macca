---
name: TryGetScriptRegistryFieldKeyAtIndex
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetScriptRegistryFieldKeyAtIndex

Reads a field key by index. Returns false without changing the output on failure.

```lua
TryGetScriptRegistryFieldKeyAtIndex(registryKey: uint32, entryIndex: integer): (boolean, Hash)
```

## Parameters

- `registryKey` (uint32): Record key in the registry.
- `entryIndex` (integer): Zero-based index below the number of entries.

## Returns

- `result` (boolean): Reads a field key by index. Returns false without changing the output on failure.
- `fieldKeyOut` (Hash): Receives the matching field key.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, fieldKeyOut = TryGetScriptRegistryFieldKeyAtIndex(0, 0)
print(result, fieldKeyOut)
```
