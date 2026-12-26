---
name: InventoryGetInventoryItemCompatibleSlots
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# InventoryGetInventoryItemCompatibleSlots

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Lists the slots provided by the item's catalogue category.

```lua
InventoryGetInventoryItemCompatibleSlots(itemHash: Hash, outSlots: bytes[8], reserved: integer = 0): (boolean, bytes[8])
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `outSlots` (bytes[8]): Initialized list reference to receive slot keys. The game can resize or replace its backing storage.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outSlots` (bytes[8]): List of matching slot keys.

## Notes

Client only.

See also: ItemDatabaseGetHasSlotCount, GetItemSlotMaxCount, GetDefaultItemSlotInfo
