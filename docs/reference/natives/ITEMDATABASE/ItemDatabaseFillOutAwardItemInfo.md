---
name: ItemDatabaseFillOutAwardItemInfo
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutAwardItemInfo

Reads one item entry in an award definition.

```lua
ItemDatabaseFillOutAwardItemInfo(awardHash: Hash, awardItemIndex: integer, outAwardItem: out<AwardItem>, reserved: integer = 0): boolean
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `awardItemIndex` (integer): Zero-based index below the number of items in the award. Observed literals include 0.
- `outAwardItem` (out<AwardItem>): Writable award-item record containing the item key and accompanying fields. At least 12 bytes are written.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutAwardItemInfo requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseGetAwardItemCount, ItemDatabaseIsBuyableAwardValid, ItemDatabaseFillOutAwardUnlockFlag
