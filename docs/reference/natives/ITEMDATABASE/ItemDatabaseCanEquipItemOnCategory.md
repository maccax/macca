---
name: ItemDatabaseCanEquipItemOnCategory
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseCanEquipItemOnCategory

Tests whether the target category offers a slot that the item can occupy.

```lua
ItemDatabaseCanEquipItemOnCategory(itemHash: Hash, targetCategory: Hash, slotHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `targetCategory` (Hash): Category key of the equipment target. It must offer the requested slot and differ from the item's category.
- `slotHash` (Hash): Slot definition key. It identifies a named position on an inventory item or its category.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the item and the target category accept the specified slot.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseCanEquipItemOnCategory(itemHash, targetCategory, slotHash))
```

See also: ItemDatabaseGetHasSlotInfo, InventoryGetInventoryItemFitSlot, ItemDatabaseGetFitsSlotCount
