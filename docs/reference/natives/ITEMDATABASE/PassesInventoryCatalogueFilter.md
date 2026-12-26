---
name: PassesInventoryCatalogueFilter
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# PassesInventoryCatalogueFilter

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a record passes the inventory filter. Missing data can let a record pass.

```lua
PassesInventoryCatalogueFilter(itemKey: Hash, filterKey: Hash, inventoryId: uint32): boolean
```

## Parameters

- `itemKey` (Hash): Item database key.
- `filterKey` (Hash): Filter key tested against the record's list.
- `inventoryId` (uint32): ID of the inventory to inspect.

## Returns

Checks whether a record passes the inventory filter. Missing data can let a record pass.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- itemKey: item database key
-- filterKey: filter key tested against the record's list
-- inventoryId: iD of the inventory to inspect
print(PassesInventoryCatalogueFilter(itemKey, filterKey, inventoryId))
```
