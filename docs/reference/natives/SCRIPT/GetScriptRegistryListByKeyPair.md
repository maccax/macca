---
name: GetScriptRegistryListByKeyPair
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# GetScriptRegistryListByKeyPair

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns a registry list view for a key pair and field.

```lua
GetScriptRegistryListByKeyPair(scopeKey: integer, subKey: integer, fieldKey: Hash): bytes[16]
```

## Parameters

- `scopeKey` (integer): Main key in the current registry.
- `subKey` (integer): Secondary registry key.
- `fieldKey` (Hash): Requested field key.

## Returns

Returns a registry list view for a key pair and field.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- scopeKey: main key in the current registry
-- subKey: secondary registry key
-- fieldKey: requested field key
print(GetScriptRegistryListByKeyPair(scopeKey, subKey, fieldKey))
```
