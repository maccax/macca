---
name: ItemDatabaseFillOutAwardUnlockFlag
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutAwardUnlockFlag

Reads one unlock-flag record attached to an award.

```lua
ItemDatabaseFillOutAwardUnlockFlag(awardHash: Hash, flagIndex: integer, outFlag: out<UnlockFlag>, reserved: integer = 0): boolean
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `flagIndex` (integer): Zero-based index below the award’s unlock-flag count. Observed literals include 0.
- `outFlag` (out<UnlockFlag>): Writable award flag record. Use the contained key to identify the unlock.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutAwardUnlockFlag requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseFillOutBuyAwardAcquireCosts, ItemDatabaseIsBuyableAwardValid, ItemDatabaseGetAwardItemCount
