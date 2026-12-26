---
name: GetScriptRegistryAlternateFieldValueCount
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetScriptRegistryAlternateFieldValueCount

Counts values in a registry field's alternate list. Returns zero if missing.

```lua
GetScriptRegistryAlternateFieldValueCount(registryKey: uint32, fieldKey: Hash): integer
```

## Parameters

- `registryKey` (uint32): Registry record key.
- `fieldKey` (Hash): Requested field key.

## Returns

The value count in the registry field's alternate list, or 0 if missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRegistryAlternateFieldValueCount(0, fieldKey))
```
