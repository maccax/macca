---
name: InventoryGetGuidFromItemId
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryGetGuidFromItemId

Finds an inventory instance for an item key, parent and slot.

```lua
InventoryGetGuidFromItemId(inventoryId: integer, parentGuid: in<ItemGuid>, itemHash: Hash, slotHash: Hash, outGuid: out<ItemGuid>): boolean
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `parentGuid` (in<ItemGuid>): Unique instance ID of the parent container, supplied by reference as four 32-bit words.
- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `slotHash` (Hash): Slot definition key. It identifies a named position on an inventory item or its category.
- `outGuid` (out<ItemGuid>): Writable 16-byte destination for the matching instance's four-word identifier.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryGetGuidFromItemId requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: InventoryGetInventoryItemChild, InventoryGetInventoryItemCountWithGuid, InventoryGetInventoryItemEquippedInSlot
