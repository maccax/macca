---
name: GetCatalogueEntryListByKey
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# GetCatalogueEntryListByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns a list view for a record or a child found by key.

```lua
GetCatalogueEntryListByKey(catalogueKey: Hash, childKey: Hash, reserved: integer): bytes[16]
```

## Parameters

- `catalogueKey` (Hash): Catalogue record key.
- `childKey` (Hash): Child key, zero for the root.
- `reserved` (integer): Reserved argument, pass zero.

## Returns

Returns a list view for a record or a child found by key.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- catalogueKey: catalogue record key
-- childKey: child key, zero for the root
-- reserved: reserved argument, pass zero
print(GetCatalogueEntryListByKey(catalogueKey, childKey, reserved))
```
