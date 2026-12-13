---
name: InventoryGetFullInventoryItemData
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryGetFullInventoryItemData

Looks up the full game-managed data for one item instance.

```lua
InventoryGetFullInventoryItemData(inventoryId: integer, itemGuid: in<ItemGuid>): GameItemData?
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `itemGuid` (in<ItemGuid>): Unique identifier of the existing inventory instance, supplied by reference as four ordered 32-bit words.

## Returns

Game-managed instance data or a null reference. Its lifetime and Lua representation are unresolved.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryGetFullInventoryItemData requires a typed game binding.
-- Game-managed instance data or a null reference. Its lifetime and Lua representation are unresolved.
```

See also: InventoryGetInventoryItem, InventoryGetItemFromCollectionIndex, InventoryGetChildrenInSlotCount
