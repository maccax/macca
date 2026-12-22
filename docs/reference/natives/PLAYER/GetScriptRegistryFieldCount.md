---
name: GetScriptRegistryFieldCount
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetScriptRegistryFieldCount

Counts fields in a registry record, or returns zero if the record is missing.

```lua
GetScriptRegistryFieldCount(registryKey: uint32): uint32
```

## Parameters

- `registryKey` (uint32): Record key in the registry.

## Returns

Counts fields in a registry record, or returns zero if the record is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetScriptRegistryFieldCount(registryKey)
```
