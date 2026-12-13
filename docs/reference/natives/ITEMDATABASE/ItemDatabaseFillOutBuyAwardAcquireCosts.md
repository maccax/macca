---
name: ItemDatabaseFillOutBuyAwardAcquireCosts
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutBuyAwardAcquireCosts

Builds the acquisition-cost list for a buyable award.

```lua
ItemDatabaseFillOutBuyAwardAcquireCosts(awardHash: Hash, outCosts: inout<CostList>, reserved: integer = 0): boolean
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `outCosts` (inout<CostList>): Initialized destination for the list of acquisition costs. Entries can contain game-managed objects.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutBuyAwardAcquireCosts requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseFillOutAwardUnlockFlag, ItemDatabaseIsBuyableAwardValid, ItemDatabaseGetAwardItemCount
