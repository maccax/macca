---
name: InventoryGetInventoryItemCountWithGuid
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# InventoryGetInventoryItemCountWithGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the stored quantity for an inventory instance.

```lua
InventoryGetInventoryItemCountWithGuid(inventoryId: integer, itemGuid: bytes[16], excludeExpired: boolean): int64
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.
- `itemGuid` (bytes[16]): Unique identifier of the existing inventory instance, supplied by reference as four ordered 32-bit words.
- `excludeExpired` (boolean): If true, a time-based exclusion can make the count zero. False reads the stored count directly.

## Returns

Quantity of this instance, or zero for a missing or excluded instance.

## Notes

Client only.

See also: InventoryGetGuidFromItemId, InventoryGetInventoryItemChild, InventoryGetInventoryItemEquippedInSlot
