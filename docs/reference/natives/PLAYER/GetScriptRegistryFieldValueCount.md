---
name: GetScriptRegistryFieldValueCount
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetScriptRegistryFieldValueCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Counts values in the primary list of a registry field. Returns zero if the field is missing.

```lua
GetScriptRegistryFieldValueCount(registryKey: uint32, fieldKey: Hash): integer
```

## Parameters

- `registryKey` (uint32): Record key in the registry.
- `fieldKey` (Hash): Key of the requested field.

## Returns

Counts values in the primary list of a registry field. Returns zero if the field is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetScriptRegistryFieldValueCount(registryKey, fieldKey)
```
