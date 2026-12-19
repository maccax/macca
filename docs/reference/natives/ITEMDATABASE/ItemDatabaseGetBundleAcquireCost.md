---
name: ItemDatabaseGetBundleAcquireCost
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseGetBundleAcquireCost

Reads one acquisition-cost entry for a bundle.

```lua
ItemDatabaseGetBundleAcquireCost(bundleHash: Hash, costIndex: integer, reserved: integer = 0): (boolean, bytes[32])
```

## Parameters

- `bundleHash` (Hash): Key of a bundle definition in the catalogue.
- `costIndex` (integer): Zero-based index below the acquisition-cost count for this key.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outCost` (bytes[32]): Cost record, including managed lists of cost components.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outCost = ItemDatabaseGetBundleAcquireCost(bundleHash, 0)
print(success, outCost)
```

See also: ItemDatabaseGetAcquireCost, ItemDatabaseGetAcquireCostsCount
