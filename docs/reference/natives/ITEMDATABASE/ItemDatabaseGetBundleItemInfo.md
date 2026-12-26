---
name: ItemDatabaseGetBundleItemInfo
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseGetBundleItemInfo

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the item entries at a selected level of a bundle.

```lua
ItemDatabaseGetBundleItemInfo(bundleHash: Hash, bundlePath: in<BundlePath>?, outBundleItems: inout<BundleItems>, reserved: integer = 0): boolean
```

## Parameters

- `bundleHash` (Hash): Key of a bundle definition in the catalogue.
- `bundlePath` (in<BundlePath>?): Optional path down the bundle hierarchy. A null path selects the root. Non-null paths contain a sequence of child keys.
- `outBundleItems` (inout<BundleItems>): Initialized destination for a game-managed list of bundle entries at the selected level.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseGetBundleItemInfo requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseGetBundleItemCount, ItemDatabaseGetBundleAcquireCostsCount, ItemDatabaseGetBundleId
