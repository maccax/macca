---
name: InventoryGetInventoryItemChild
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# InventoryGetInventoryItemChild

Reads a direct child of an inventory instance by index.

```lua
InventoryGetInventoryItemChild(inventoryId: integer, parentGuid: bytes[16], childIndex: integer): (boolean, bytes[64])
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `parentGuid` (bytes[16]): Unique instance ID of the parent container, supplied by reference as four 32-bit words.
- `childIndex` (integer): Zero-based index in the parent's complete list of direct children.

## Returns

- `found` (boolean): True on successful lookup. Read the output only after success.
- `outInstance` (bytes[64]): Item instance, optional parent, slot, quantity and child count.

## Notes

Client only.

See also: InventoryGetGuidFromItemId, InventoryGetInventoryItemCountWithGuid, InventoryGetInventoryItemEquippedInSlot
