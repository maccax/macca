---
name: InventoryGetChildrenInSlotCount
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryGetChildrenInSlotCount

Counts direct children occupying one slot of a parent instance.

```lua
InventoryGetChildrenInSlotCount(inventoryId: integer, parentGuid: in<ItemGuid>, slotHash: Hash): integer
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `parentGuid` (in<ItemGuid>): Unique instance ID of the parent container, supplied by reference as four 32-bit words.
- `slotHash` (Hash): Slot definition key. It identifies a named position on an inventory item or its category. Observed literals include 0x9FD13851.

## Returns

Number of immediate children matching the slot, or zero if none match or the parent is missing.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryGetChildrenInSlotCount requires a typed game binding.
-- Number of immediate children matching the slot, or zero if none match or the parent is missing.
```

See also: InventoryGetItemFromCollectionIndex, InventoryGetInventoryItemEquippedInSlot, InventoryGetInventoryItem
