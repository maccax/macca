---
name: ItemDatabaseGetBundleItemCount
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# ItemDatabaseGetBundleItemCount

Counts the immediate item entries at the root of a bundle.

```lua
ItemDatabaseGetBundleItemCount(bundleHash: Hash, reserved: integer = 0): integer
```

## Parameters

- `bundleHash` (Hash): Key of a bundle definition in the catalogue.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Number of immediate entries at the bundle root, or zero for a missing bundle.

## Notes

Client only. The named call reads the root. Nested selection requires a structured path.

See also: ItemDatabaseGetBundleItemInfo, ItemDatabaseGetBundleAcquireCostsCount, ItemDatabaseGetBundleId
