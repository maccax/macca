---
name: ItemDatabaseGetAwardCostModifiers
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseGetAwardCostModifiers

Copies the cost modifiers attached to an award.

```lua
ItemDatabaseGetAwardCostModifiers(awardHash: Hash, outModifiers: out<Modifiers>, reserved: integer = 0): boolean
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `outModifiers` (out<Modifiers>): Writable price or cost modifier record. Its complete layout depends on the catalogue entry.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseGetAwardCostModifiers requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseGetAwardUnlockFlagCount, ItemDatabaseGetItemPriceModifiers, ItemDatabaseFillOutBuyAwardAcquireCosts
