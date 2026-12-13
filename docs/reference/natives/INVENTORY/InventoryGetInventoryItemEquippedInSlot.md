---
name: InventoryGetInventoryItemEquippedInSlot
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryGetInventoryItemEquippedInSlot

Reads the indexed child occupying a specified slot on a parent instance.

```lua
InventoryGetInventoryItemEquippedInSlot(inventoryId: integer, parentGuid: in<ItemGuid>, slotHash: Hash, slotIndex: integer, outInstance: out<InventoryItem>): boolean
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `parentGuid` (in<ItemGuid>): Unique instance ID of the parent container, supplied by reference as four 32-bit words.
- `slotHash` (Hash): Slot definition key. It identifies a named position on an inventory item or its category. Observed literals include 0x7A78C04D, 0x9FD13851.
- `slotIndex` (integer): Zero-based match number among children in this slot. Start at 0 and stop before its child count.
- `outInstance` (out<InventoryItem>): Writable instance record. It includes instance and parent IDs, item key, slot, quantity and child count.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryGetInventoryItemEquippedInSlot requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: InventoryGetChildrenInSlotCount, InventoryGetItemFromCollectionIndex, InventoryGetInventoryItemChild
