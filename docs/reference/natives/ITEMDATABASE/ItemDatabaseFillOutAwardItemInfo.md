---
name: ItemDatabaseFillOutAwardItemInfo
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseFillOutAwardItemInfo

Reads one item entry in an award definition.

```lua
ItemDatabaseFillOutAwardItemInfo(awardHash: Hash, awardItemIndex: integer, reserved: integer = 0): (boolean, bytes[16])
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `awardItemIndex` (integer): Zero-based index below the number of items in the award.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outAwardItem` (bytes[16]): Item key and two award values.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outAwardItem = ItemDatabaseFillOutAwardItemInfo(awardHash, 0)
print(success, outAwardItem)
```

See also: ItemDatabaseGetAwardItemCount, ItemDatabaseIsBuyableAwardValid, ItemDatabaseFillOutAwardUnlockFlag
