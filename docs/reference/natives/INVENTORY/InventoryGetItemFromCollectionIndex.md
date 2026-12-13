---
name: InventoryGetItemFromCollectionIndex
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryGetItemFromCollectionIndex

Reads one inventory item from a filtered collection.

```lua
InventoryGetItemFromCollectionIndex(inventoryCollection: integer, collectionIndex: integer, outInstance: out<InventoryItem>): boolean
```

## Parameters

- `inventoryCollection` (integer): Handle returned by the inventory collection creator. Live collection slots range from 0 through 4.
- `collectionIndex` (integer): Zero-based index below the size returned when the collection was created. Observed literals include 0.
- `outInstance` (out<InventoryItem>): Writable instance record. It includes instance and parent IDs, item key, slot, quantity and child count.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryGetItemFromCollectionIndex requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: InventoryGetChildrenInSlotCount, InventoryGetInventoryItem, InventoryGetInventoryItemEquippedInSlot
