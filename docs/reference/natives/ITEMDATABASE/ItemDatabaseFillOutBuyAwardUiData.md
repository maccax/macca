---
name: ItemDatabaseFillOutBuyAwardUiData
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutBuyAwardUiData

Reads the display data of a buyable award.

```lua
ItemDatabaseFillOutBuyAwardUiData(awardHash: Hash, outUiData: out<DisplayData>, reserved: integer = 0): boolean
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `outUiData` (out<DisplayData>): Writable display-data record. Its managed fields require a correctly initialized destination.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutBuyAwardUiData requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseFillOutBundleUiData, ItemDatabaseFillOutUiData
