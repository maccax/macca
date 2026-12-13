---
name: ItemDatabaseGetPriorityAccessAward
kind: native
category: ITEMDATABASE
status: experimental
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

Client only.

See also: ItemDatabaseFillOutAwardItemInfo, ItemDatabaseGetAwardItemCount, ItemDatabaseIsBuyableAwardValid
