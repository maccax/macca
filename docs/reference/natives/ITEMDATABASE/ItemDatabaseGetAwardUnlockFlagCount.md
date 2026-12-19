---
name: ItemDatabaseGetAwardUnlockFlagCount
kind: native
category: ITEMDATABASE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseGetAwardUnlockFlagCount(awardHash))
```

See also: ItemDatabaseGetAwardCostModifiers, ItemDatabaseGetItemPriceModifiers, ItemDatabaseFillOutBuyAwardAcquireCosts
