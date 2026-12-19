---
name: InventoryGetInventoryItem
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# InventoryGetInventoryItem

Reads an inventory instance by its unique identifier.

```lua
InventoryGetInventoryItem(inventoryId: integer, itemGuid: bytes[16]): (boolean, bytes[64])
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `itemGuid` (bytes[16]): Unique identifier of the existing inventory instance, supplied by reference as four ordered 32-bit words.

## Returns

- `found` (boolean): True on successful lookup. Read the output only after success.
- `outInstance` (bytes[64]): Item instance, optional parent, slot, quantity and child count.

## Notes

The observed trailing zero is unused by this version.

See also: InventoryGetItemFromCollectionIndex, InventoryGetChildrenInSlotCount, InventoryGetFullInventoryItemData
