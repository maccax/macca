---
name: ItemDatabaseGetBundleAcquireCostsCount
kind: native
category: ITEMDATABASE
status: experimental
confidence: verified
---

# ItemDatabaseGetBundleAcquireCostsCount

Counts the acquisition-cost entries for a bundle key.

```lua
ItemDatabaseGetBundleAcquireCostsCount(bundleHash: Hash, reserved: integer = 0): uint32
```

## Parameters

- `bundleHash` (Hash): Key of a bundle definition in the catalogue.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Number of acquisition-cost entries, from 0 through 65535. Zero also covers a missing definition.

## Notes

Client only.

See also: ItemDatabaseGetBundleId, ItemDatabaseGetBundleItemCount, ItemDatabaseGetBundleItemInfo
