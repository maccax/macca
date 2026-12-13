---
name: ItemDatabaseGetHasSlotInfo
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseGetHasSlotInfo

Reads one slot definition provided by a category.

```lua
ItemDatabaseGetHasSlotInfo(categoryKey: Hash, slotIndexDef: integer, outSlotInfo: out<SlotInfo>, reserved: integer = 0): boolean
```

## Parameters

- `categoryKey` (Hash): Catalogue item-category key owning the slot definitions.
- `slotIndexDef` (integer): Zero-based index below the number of slots offered by the category.
- `outSlotInfo` (out<SlotInfo>): Writable record of three 32-bit words: the slot key, a signed numeric field and an additional key or value.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseGetHasSlotInfo requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: InventoryGetInventoryItemFitSlot, ItemDatabaseCanEquipItemOnCategory, GetItemSlotMaxCount
