---
name: InventoryGetInventoryItemEquippedInSlot
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# InventoryGetInventoryItemEquippedInSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the indexed child occupying a specified slot on a parent instance.

```lua
InventoryGetInventoryItemEquippedInSlot(inventoryId: integer, parentGuid: bytes[16], slotHash: Hash, slotIndex: integer): (boolean, bytes[64])
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `parentGuid` (bytes[16]): Unique instance ID of the parent container, supplied by reference as four 32-bit words.
- `slotHash` (Hash): Slot definition key. It identifies a named position on an inventory item or its category.
- `slotIndex` (integer): Zero-based match number among children in this slot. Start at 0 and stop before its child count.

## Returns

- `found` (boolean): True on successful lookup. Read the output only after success.
- `outInstance` (bytes[64]): Item instance, optional parent, slot, quantity and child count.

## Notes

Client only.

See also: InventoryGetChildrenInSlotCount, InventoryGetItemFromCollectionIndex, InventoryGetInventoryItemChild
