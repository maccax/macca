---
name: ItemDatabaseFillOutAwardUnlockFlag
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseFillOutAwardUnlockFlag

Reads one unlock-flag record attached to an award.

```lua
ItemDatabaseFillOutAwardUnlockFlag(awardHash: Hash, flagIndex: integer, reserved: integer = 0): (boolean, bytes[16])
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `flagIndex` (integer): Zero-based index below the award's unlock-flag count. Observed literals include 0.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outFlag` (bytes[16]): Award flag record. Use the contained key to identify the unlock.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outFlag = ItemDatabaseFillOutAwardUnlockFlag(awardHash, 0)
print(success, outFlag)
```

See also: ItemDatabaseFillOutBuyAwardAcquireCosts, ItemDatabaseIsBuyableAwardValid, ItemDatabaseGetAwardItemCount
