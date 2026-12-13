---
name: ItemDatabaseFillOutItemInfo
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutItemInfo

Copies the basic catalogue fields of an item into an output record.

```lua
ItemDatabaseFillOutItemInfo(itemHash: Hash, outItemInfo: out<ItemInfo>, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `outItemInfo` (out<ItemInfo>): Writable basic item record. The lookup fills 36 bytes, including item and category keys.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutItemInfo requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseIsKeyValid, ItemDatabaseDoesItemHaveTag, ItemDatabaseFillOutItemByName
