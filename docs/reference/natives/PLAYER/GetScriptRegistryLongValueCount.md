---
name: GetScriptRegistryLongValueCount
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetScriptRegistryLongValueCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
