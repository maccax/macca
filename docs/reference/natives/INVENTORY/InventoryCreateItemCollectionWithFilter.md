---
name: InventoryCreateItemCollectionWithFilter
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# InventoryCreateItemCollectionWithFilter

Builds an inventory collection from a filter and writes its size.

```lua
InventoryCreateItemCollectionWithFilter(inventoryId: integer, inventoryFilter: bytes[56]): (integer, integer)
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `inventoryFilter` (bytes[56]): Inventory filter record, including an instance identifier. Its complete field definitions are unknown.

## Returns

- `collection` (integer): A collection handle in 0 through 4 on success, or -1 on failure. Release successful collections after use.
- `outCount` (integer): Entry count in the new collection.

## Notes

Client only.

See also: InventoryReleaseItemCollection
