---
name: ItemDatabaseFillOutBundleUiData
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutBundleUiData

Fills the display record for a bundle.

```lua
ItemDatabaseFillOutBundleUiData(bundleHash: Hash, outUiData: out<DisplayData>, reserved: integer = 0): boolean
```

## Parameters

- `bundleHash` (Hash): Key of a bundle definition in the catalogue.
- `outUiData` (out<DisplayData>): Writable display-data record. Its managed fields require a correctly initialized destination.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Always true after the call completes. Inspect the output to determine whether display data exists.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutBundleUiData requires a typed game binding.
-- Always true after the call completes. Inspect the output to determine whether display data exists.
```

See also: ItemDatabaseFillOutUiData, ItemDatabaseFillOutBuyAwardUiData
