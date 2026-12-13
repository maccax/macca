---
name: ItemDatabaseFillOutItemByName
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutItemByName

Builds the detailed catalogue record for an item name hash.

```lua
ItemDatabaseFillOutItemByName(itemHash: Hash, outItemDetails: out<ItemDetails>, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `outItemDetails` (out<ItemDetails>): Writable detailed item record with game-managed fields. Its full layout is unresolved.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutItemByName requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseDoesItemHaveTag, ItemDatabaseFillOutItemInfo, ItemDatabaseIsKeyValid
