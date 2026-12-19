---
name: InventoryGetItemFromCollectionIndex
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# InventoryGetItemFromCollectionIndex

Reads one inventory item from a filtered collection.

```lua
InventoryGetItemFromCollectionIndex(inventoryCollection: integer, collectionIndex: integer): (boolean, bytes[64])
```

## Parameters

- `inventoryCollection` (integer): Handle returned by the inventory collection creator. Live collection slots range from 0 through 4.
- `collectionIndex` (integer): Zero-based index below the size returned when the collection was created.

## Returns

- `found` (boolean): True on successful lookup. Read the output only after success.
- `outInstance` (bytes[64]): Item instance, optional parent, slot, quantity and child count.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, outInstance = InventoryGetItemFromCollectionIndex(0, 0)
print(found, outInstance)
```

See also: InventoryGetChildrenInSlotCount, InventoryGetInventoryItem, InventoryGetInventoryItemEquippedInSlot
