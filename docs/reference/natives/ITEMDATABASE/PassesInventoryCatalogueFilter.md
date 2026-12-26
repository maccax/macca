---
name: PassesInventoryCatalogueFilter
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# PassesInventoryCatalogueFilter

Checks whether a record passes the inventory filter. Missing data can let a record pass.

```lua
PassesInventoryCatalogueFilter(itemKey: Hash, filterKey: Hash, inventoryId: uint32): boolean
```

## Parameters

- `itemKey` (Hash): Item database key.
- `filterKey` (Hash): Filter key tested against the record's list.
- `inventoryId` (uint32): ID of the inventory to inspect.

## Returns

True if the record passes the inventory filter, possibly because data is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(PassesInventoryCatalogueFilter(itemKey, filterKey, 0))
```
