---
name: ItemDatabaseGetHasSlotCount
kind: native
category: ITEMDATABASE
status: experimental
confidence: verified
---

# ItemDatabaseGetHasSlotCount

Counts the slot definitions provided by an item category.

```lua
ItemDatabaseGetHasSlotCount(categoryKey: Hash, reserved: integer = 0): uint32
```

## Parameters

- `categoryKey` (Hash): Catalogue item-category key owning the slot definitions.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Count of offered slot definitions, from 0 through 65535. A missing category has count 0.

## Notes

Client only.

See also: GetItemSlotMaxCount, InventoryGetInventoryItemCompatibleSlots, InventoryGetInventoryItemFitSlot
