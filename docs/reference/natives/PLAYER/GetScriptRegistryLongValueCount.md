---
name: GetScriptRegistryLongValueCount
kind: native
category: PLAYER
status: experimental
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

Counts eight-byte values stored directly on the record. Returns zero for a missing record.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetScriptRegistryLongValueCount(registryKey)
```
