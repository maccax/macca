---
name: ItemDatabaseGetFitsSlotCount
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseGetFitsSlotCount

Counts the slots that members of an item category fit.

```lua
ItemDatabaseGetFitsSlotCount(categoryKey: Hash, reserved: integer = 0): uint32
```

## Parameters

- `categoryKey` (Hash): Catalogue item-category key owning the slot definitions.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Number of compatible slot keys, from 0 through 65535. A missing category returns zero.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseGetFitsSlotCount(categoryKey))
```

See also: ItemDatabaseGetFitsSlotInfo, ItemDatabaseCanEquipItemOnCategory, ItemDatabaseGetHasSlotInfo
