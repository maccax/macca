---
name: InventoryGetInventoryItem
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryGetInventoryItem

Reads an inventory instance by its unique identifier.

```lua
InventoryGetInventoryItem(inventoryId: integer, itemGuid: in<ItemGuid>, outInstance: out<InventoryItem>): boolean
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `itemGuid` (in<ItemGuid>): Unique identifier of the existing inventory instance, supplied by reference as four ordered 32-bit words.
- `outInstance` (out<InventoryItem>): Writable instance record. It includes instance and parent IDs, item key, slot, quantity and child count.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation. The observed trailing zero is unused by this version.

## Example

```lua
-- InventoryGetInventoryItem requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: InventoryGetItemFromCollectionIndex, InventoryGetChildrenInSlotCount, InventoryGetFullInventoryItemData
