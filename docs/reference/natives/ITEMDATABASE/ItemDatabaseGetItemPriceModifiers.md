---
name: ItemDatabaseGetItemPriceModifiers
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseGetItemPriceModifiers

Copies the price modifiers attached to an item.

```lua
ItemDatabaseGetItemPriceModifiers(itemHash: Hash, outModifiers: out<Modifiers>, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `outModifiers` (out<Modifiers>): Writable price or cost modifier record. Its complete layout depends on the catalogue entry.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseGetItemPriceModifiers requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseGetAwardUnlockFlagCount, ItemDatabaseGetAwardCostModifiers, ItemDatabaseFillOutBuyAwardAcquireCosts
