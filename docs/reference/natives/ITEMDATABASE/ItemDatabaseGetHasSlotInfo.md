---
name: ItemDatabaseGetHasSlotInfo
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseGetHasSlotInfo

Reads one slot definition provided by a category.

```lua
ItemDatabaseGetHasSlotInfo(categoryKey: Hash, slotIndexDef: integer, reserved: integer = 0): (boolean, bytes[16])
```

## Parameters

- `categoryKey` (Hash): Catalogue item-category key owning the slot definitions.
- `slotIndexDef` (integer): Zero-based index below the number of slots offered by the category.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outSlotInfo` (bytes[16]): Slot key, signed value and additional word.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outSlotInfo = ItemDatabaseGetHasSlotInfo(categoryKey, 0)
print(success, outSlotInfo)
```

See also: InventoryGetInventoryItemFitSlot, ItemDatabaseCanEquipItemOnCategory, GetItemSlotMaxCount
