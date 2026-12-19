---
name: ItemDatabaseIsBuyableAwardValid
kind: native
category: ITEMDATABASE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseIsBuyableAwardValid(awardHash))
```

See also: ItemDatabaseGetAwardItemCount, ItemDatabaseFillOutAwardItemInfo, ItemDatabaseFillOutAwardUnlockFlag
