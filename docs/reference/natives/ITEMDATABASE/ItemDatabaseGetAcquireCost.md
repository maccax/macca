---
name: ItemDatabaseGetAcquireCost
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseGetAcquireCost

Reads one entry from an item's list of acquisition costs.

```lua
ItemDatabaseGetAcquireCost(itemHash: Hash, costIndex: integer, outCost: out<AcquisitionCost>, costOption: integer = 0, costContext: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `costIndex` (integer): Zero-based index below the acquisition-cost count for this key.
- `outCost` (out<AcquisitionCost>): Writable cost record, including managed lists of cost components.
- `costOption` (integer): Compatibility selector for the cost context. This read uses the basic cost path and does not consult the selector. Pass 0. Observed literals include 0.
- `costContext` (integer): Additional evaluation context. Pass 0. This basic cost lookup bypasses contextual evaluation. Observed literals include 0.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseGetAcquireCost requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseGetAcquireCostsCount, ItemDatabaseGetBundleAcquireCost
