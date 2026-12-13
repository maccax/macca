---
name: InventoryGetInventoryItemChild
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryGetInventoryItemChild

Reads a direct child of an inventory instance by index.

```lua
InventoryGetInventoryItemChild(inventoryId: integer, parentGuid: in<ItemGuid>, childIndex: integer, outInstance: out<InventoryItem>): boolean
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `parentGuid` (in<ItemGuid>): Unique instance ID of the parent container, supplied by reference as four 32-bit words.
- `childIndex` (integer): Zero-based index in the parent’s complete list of direct children.
- `outInstance` (out<InventoryItem>): Writable instance record. It includes instance and parent IDs, item key, slot, quantity and child count.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryGetInventoryItemChild requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: InventoryGetGuidFromItemId, InventoryGetInventoryItemCountWithGuid, InventoryGetInventoryItemEquippedInSlot
