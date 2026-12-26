---
name: GetScriptRegistryListByKey
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# GetScriptRegistryListByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns a registry list view for one key and field.

```lua
GetScriptRegistryListByKey(scopeKey: integer, fieldKey: Hash): bytes[16]
```

## Parameters

- `scopeKey` (integer): Main key in the current registry.
- `fieldKey` (Hash): Requested field key.

## Returns

Returns a registry list view for one key and field.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- scopeKey: main key in the current registry
-- fieldKey: requested field key
print(GetScriptRegistryListByKey(scopeKey, fieldKey))
```
