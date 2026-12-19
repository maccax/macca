---
name: ItemDatabaseFillOutBuyAwardAcquireCosts
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# ItemDatabaseFillOutBuyAwardAcquireCosts

Builds the acquisition-cost list for a buyable award.

```lua
ItemDatabaseFillOutBuyAwardAcquireCosts(awardHash: Hash, outCosts: bytes[8], reserved: integer = 0): (boolean, bytes[8])
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `outCosts` (bytes[8]): Initialized destination for the list of acquisition costs. Entries can contain game-managed objects.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outCosts` (bytes[8]): List of matching costs.

## Notes

Client only.

See also: ItemDatabaseFillOutAwardUnlockFlag, ItemDatabaseIsBuyableAwardValid, ItemDatabaseGetAwardItemCount
