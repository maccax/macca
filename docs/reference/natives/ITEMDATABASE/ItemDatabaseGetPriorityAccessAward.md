---
name: ItemDatabaseGetPriorityAccessAward
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseGetPriorityAccessAward

Tests for an entry in the priority-access award catalogue.

```lua
ItemDatabaseGetPriorityAccessAward(awardHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if a priority-access award record exists for the key.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseGetPriorityAccessAward(awardHash))
```

See also: ItemDatabaseFillOutAwardItemInfo, ItemDatabaseGetAwardItemCount, ItemDatabaseIsBuyableAwardValid
