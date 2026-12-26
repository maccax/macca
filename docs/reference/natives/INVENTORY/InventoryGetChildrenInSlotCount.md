---
name: InventoryGetChildrenInSlotCount
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# InventoryGetChildrenInSlotCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Counts direct children occupying one slot of a parent instance.

```lua
InventoryGetChildrenInSlotCount(inventoryId: integer, parentGuid: bytes[16], slotHash: Hash): integer
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `parentGuid` (bytes[16]): Unique instance ID of the parent container, supplied by reference as four 32-bit words.
- `slotHash` (Hash): Slot definition key. It identifies a named position on an inventory item or its category.

## Returns

Number of immediate children matching the slot, or zero if none match or the parent is missing.

## Notes

Client only.

See also: InventoryGetItemFromCollectionIndex, InventoryGetInventoryItemEquippedInSlot, InventoryGetInventoryItem
