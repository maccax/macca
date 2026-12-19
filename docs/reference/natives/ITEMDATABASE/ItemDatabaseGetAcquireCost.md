---
name: ItemDatabaseGetAcquireCost
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseGetAcquireCost

Reads one entry from an item's list of acquisition costs.

```lua
ItemDatabaseGetAcquireCost(itemHash: Hash, costIndex: integer, costOption: integer = 0, costContext: integer = 0): (boolean, bytes[32])
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `costIndex` (integer): Zero-based index below the acquisition-cost count for this key.
- `costOption` (integer): Compatibility selector for the cost context. This read uses the basic cost path and does not consult the selector. Pass 0. Observed literals include 0.
- `costContext` (integer): Additional evaluation context. Pass 0. This basic cost lookup bypasses contextual evaluation. Observed literals include 0.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outCost` (bytes[32]): Cost record, including managed lists of cost components.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outCost = ItemDatabaseGetAcquireCost(itemHash, 0)
print(success, outCost)
```

See also: ItemDatabaseGetAcquireCostsCount, ItemDatabaseGetBundleAcquireCost
