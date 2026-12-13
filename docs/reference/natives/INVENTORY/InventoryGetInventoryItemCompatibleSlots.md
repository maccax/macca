---
name: InventoryGetInventoryItemCompatibleSlots
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# InventoryGetInventoryItemCompatibleSlots

Lists the slots provided by the item’s catalogue category.

```lua
InventoryGetInventoryItemCompatibleSlots(itemHash: Hash, outSlots: inout<SlotList>, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `outSlots` (inout<SlotList>): Initialized list reference to receive slot keys. The game can resize or replace its backing storage.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- InventoryGetInventoryItemCompatibleSlots requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseGetHasSlotCount, GetItemSlotMaxCount, GetDefaultItemSlotInfo
