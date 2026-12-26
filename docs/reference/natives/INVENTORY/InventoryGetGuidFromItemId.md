---
name: InventoryGetGuidFromItemId
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# InventoryGetGuidFromItemId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds an inventory instance for an item key, parent and slot.

```lua
InventoryGetGuidFromItemId(inventoryId: integer, parentGuid: bytes[16], itemHash: Hash, slotHash: Hash): (boolean, bytes[16])
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `parentGuid` (bytes[16]): Unique instance ID of the parent container, supplied by reference as four 32-bit words.
- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `slotHash` (Hash): Slot definition key. It identifies a named position on an inventory item or its category.

## Returns

- `found` (boolean): True on successful lookup. Read the output only after success.
- `outGuid` (bytes[16]): Instance ID as four 32-bit words.

## Notes

Client only.

See also: InventoryGetInventoryItemChild, InventoryGetInventoryItemCountWithGuid, InventoryGetInventoryItemEquippedInSlot
