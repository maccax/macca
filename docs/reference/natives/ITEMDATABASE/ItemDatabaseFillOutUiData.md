---
name: ItemDatabaseFillOutUiData
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutUiData

Fills the item display record, using empty display data when the lookup fails.

```lua
ItemDatabaseFillOutUiData(itemHash: Hash, outUiData: out<DisplayData>, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash. Observed literals include 0xC3A087DC.
- `outUiData` (out<DisplayData>): Writable display-data record. Its managed fields require a correctly initialized destination.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Always true after the call completes. Inspect the output to determine whether display data exists.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutUiData requires a typed game binding.
-- Always true after the call completes. Inspect the output to determine whether display data exists.
```

See also: ItemDatabaseFillOutBundleUiData, ItemDatabaseFillOutBuyAwardUiData
