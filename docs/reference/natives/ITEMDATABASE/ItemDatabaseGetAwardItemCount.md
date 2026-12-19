---
name: ItemDatabaseGetAwardItemCount
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseGetAwardItemCount

Counts the item entries in an award.

```lua
ItemDatabaseGetAwardItemCount(awardHash: Hash, reserved: integer = 0): uint32
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Number of item entries in the award, from 0 through 65535. Zero also covers a missing award.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseGetAwardItemCount(awardHash))
```

See also: ItemDatabaseFillOutAwardItemInfo, ItemDatabaseIsBuyableAwardValid, ItemDatabaseFillOutAwardUnlockFlag
