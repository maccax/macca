---
name: ItemDatabaseIsBuyableAwardValid
kind: native
category: ITEMDATABASE
status: experimental
confidence: verified
---

# ItemDatabaseIsBuyableAwardValid

Tests whether a buyable award definition exists.

```lua
ItemDatabaseIsBuyableAwardValid(awardHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the key resolves to a definition in this catalogue.

## Notes

Client only.

See also: ItemDatabaseGetAwardItemCount, ItemDatabaseFillOutAwardItemInfo, ItemDatabaseFillOutAwardUnlockFlag
