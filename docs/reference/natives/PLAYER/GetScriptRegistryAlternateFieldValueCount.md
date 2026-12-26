---
name: GetScriptRegistryAlternateFieldValueCount
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetScriptRegistryAlternateFieldValueCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Counts values in a registry field's alternate list. Returns zero if missing.

```lua
GetScriptRegistryAlternateFieldValueCount(registryKey: uint32, fieldKey: Hash): integer
```

## Parameters

- `registryKey` (uint32): Registry record key.
- `fieldKey` (Hash): Requested field key.

## Returns

Counts values in a registry field's alternate list. Returns zero if missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- registryKey: registry record key
-- fieldKey: requested field key
print(GetScriptRegistryAlternateFieldValueCount(registryKey, fieldKey))
```
