---
name: GetScriptRegistryFieldValueCount
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetScriptRegistryFieldValueCount

Counts values in the primary list of a registry field. Returns zero if the field is missing.

```lua
GetScriptRegistryFieldValueCount(registryKey: uint32, fieldKey: Hash): integer
```

## Parameters

- `registryKey` (uint32): Record key in the registry.
- `fieldKey` (Hash): Key of the requested field.

## Returns

The value count in the registry field's primary list, or 0 if the field is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRegistryFieldValueCount(0, fieldKey))
```
