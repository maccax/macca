---
name: ItemDatabaseGetFitsSlotInfo
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseGetFitsSlotInfo

Reads one compatible slot key for an item category.

```lua
ItemDatabaseGetFitsSlotInfo(categoryKey: Hash, fitIndex: integer, outSlotHash: out<Hash>, reserved: integer = 0): boolean
```

## Parameters

- `categoryKey` (Hash): Catalogue item-category key owning the slot definitions.
- `fitIndex` (integer): Zero-based index below the category's compatible-slot count.
- `outSlotHash` (out<Hash>): Writable 32-bit key of the slot at the selected index.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseGetFitsSlotInfo requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseGetFitsSlotCount, ItemDatabaseCanEquipItemOnCategory, ItemDatabaseGetHasSlotInfo
