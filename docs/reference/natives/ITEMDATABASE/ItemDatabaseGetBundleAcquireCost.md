---
name: ItemDatabaseGetBundleAcquireCost
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseGetBundleAcquireCost

Reads one acquisition-cost entry for a bundle.

```lua
ItemDatabaseGetBundleAcquireCost(bundleHash: Hash, costIndex: integer, outCost: out<AcquisitionCost>, reserved: integer = 0): boolean
```

## Parameters

- `bundleHash` (Hash): Key of a bundle definition in the catalogue.
- `costIndex` (integer): Zero-based index below the acquisition-cost count for this key.
- `outCost` (out<AcquisitionCost>): Writable cost record, including managed lists of cost components.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseGetBundleAcquireCost requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseGetAcquireCost, ItemDatabaseGetAcquireCostsCount
