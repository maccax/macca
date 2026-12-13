---
name: InventoryGetInventoryItemCountWithGuid
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryGetInventoryItemCountWithGuid

Reads the stored quantity for an inventory instance.

```lua
InventoryGetInventoryItemCountWithGuid(inventoryId: integer, itemGuid: in<ItemGuid>, excludeExpired: boolean): int64
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `itemGuid` (in<ItemGuid>): Unique identifier of the existing inventory instance, supplied by reference as four ordered 32-bit words.
- `excludeExpired` (boolean): If true, a time-based exclusion can make the count zero. False reads the stored count directly.

## Returns

Quantity of this instance, or zero for a missing or excluded instance.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryGetInventoryItemCountWithGuid requires a typed game binding.
-- Quantity of this instance, or zero for a missing or excluded instance.
```

See also: InventoryGetGuidFromItemId, InventoryGetInventoryItemChild, InventoryGetInventoryItemEquippedInSlot
