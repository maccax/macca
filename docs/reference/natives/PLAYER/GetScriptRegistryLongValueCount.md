---
name: GetScriptRegistryLongValueCount
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetScriptRegistryLongValueCount

Counts eight-byte values stored directly on the record. Returns zero for a missing record.

```lua
GetScriptRegistryLongValueCount(registryKey: uint32): integer
```

## Parameters

- `registryKey` (uint32): Record key in the registry.

## Returns

The count of eight-byte values stored directly on the record, or 0 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRegistryLongValueCount(0))
```
