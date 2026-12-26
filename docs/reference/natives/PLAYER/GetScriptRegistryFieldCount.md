---
name: GetScriptRegistryFieldCount
kind: native
category: PLAYER
status: stable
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

The registry record's field count, or 0 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRegistryFieldCount(0))
```
