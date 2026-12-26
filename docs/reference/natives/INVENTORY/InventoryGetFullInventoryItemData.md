---
name: InventoryGetFullInventoryItemData
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# InventoryGetFullInventoryItemData

Looks up the full game-managed data for one item instance.

```lua
InventoryGetFullInventoryItemData(inventoryId: integer, itemGuid: bytes[16]): int64
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `itemGuid` (bytes[16]): Unique identifier of the existing inventory instance, supplied by reference as four ordered 32-bit words.

## Returns

Game-managed instance data or a null reference. Its lifetime and Lua representation are not known yet.

## Notes

Client only.

See also: InventoryGetInventoryItem, InventoryGetItemFromCollectionIndex, InventoryGetChildrenInSlotCount
