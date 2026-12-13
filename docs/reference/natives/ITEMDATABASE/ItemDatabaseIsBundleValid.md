---
name: ItemDatabaseIsBundleValid
kind: native
category: ITEMDATABASE
status: experimental
confidence: verified
---

# ItemDatabaseIsBundleValid

Looks up a bundle definition by its catalogue key.

```lua
ItemDatabaseIsBundleValid(bundleHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `bundleHash` (Hash): Key of a bundle definition in the catalogue.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the key resolves to a definition in this catalogue.

## Notes

Client only.

See also: ItemDatabaseGetBundleId, ItemDatabaseGetBundleAcquireCostsCount, ItemDatabaseGetBundleItemCount
