---
name: ItemDatabaseGetFitsSlotInfo
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseGetFitsSlotInfo

Reads one compatible slot key for an item category.

```lua
ItemDatabaseGetFitsSlotInfo(categoryKey: Hash, fitIndex: integer, reserved: integer = 0): (boolean, Hash)
```

## Parameters

- `categoryKey` (Hash): Catalogue item-category key owning the slot definitions.
- `fitIndex` (integer): Zero-based index below the category's compatible-slot count.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outSlotHash` (Hash): Key of the compatible slot.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outSlotHash = ItemDatabaseGetFitsSlotInfo(categoryKey, 0)
print(success, outSlotHash)
```

See also: ItemDatabaseGetFitsSlotCount, ItemDatabaseCanEquipItemOnCategory, ItemDatabaseGetHasSlotInfo
