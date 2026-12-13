---
name: ItemDatabaseGetAwardUnlockFlagCount
kind: native
category: ITEMDATABASE
status: experimental
confidence: verified
---

# ItemDatabaseGetAwardUnlockFlagCount

Counts the unlock flags attached to an award.

```lua
ItemDatabaseGetAwardUnlockFlagCount(awardHash: Hash, reserved: integer = 0): uint32
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Number of unlock flags in the award, from 0 through 65535. A missing award returns zero.

## Notes

Client only.

See also: ItemDatabaseGetAwardCostModifiers, ItemDatabaseGetItemPriceModifiers, ItemDatabaseFillOutBuyAwardAcquireCosts
