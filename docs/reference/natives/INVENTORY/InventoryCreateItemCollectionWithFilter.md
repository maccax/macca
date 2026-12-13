---
name: InventoryCreateItemCollectionWithFilter
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryCreateItemCollectionWithFilter

Builds an inventory collection from a filter and writes its size.

```lua
InventoryCreateItemCollectionWithFilter(inventoryId: integer, inventoryFilter: in<InventoryFilter>, outCount: out<int32>): integer
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `inventoryFilter` (in<InventoryFilter>): Inventory filter record, including an instance identifier. Its complete field definitions are unknown.
- `outCount` (out<int32>): Writable 32-bit result for the number of matching entries. Read it after successful collection creation.

## Returns

A collection handle in 0 through 4 on success, or -1 on failure. Release successful collections after use.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryCreateItemCollectionWithFilter requires a typed game binding.
-- A collection handle in 0 through 4 on success, or -1 on failure. Release successful collections after use.
```

See also: InventoryReleaseItemCollection
