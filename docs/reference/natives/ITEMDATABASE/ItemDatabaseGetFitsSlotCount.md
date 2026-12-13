---
name: ItemDatabaseGetFitsSlotCount
kind: native
category: ITEMDATABASE
status: experimental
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

Client only.

See also: ItemDatabaseGetFitsSlotInfo, ItemDatabaseCanEquipItemOnCategory, ItemDatabaseGetHasSlotInfo
