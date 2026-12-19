---
name: ItemDatabaseGetBundleItemCount
kind: native
category: ITEMDATABASE
status: stable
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

Client only. The named call reads the root. Nested selection requires a structured path. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseGetBundleItemCount(bundleHash))
```

See also: ItemDatabaseGetBundleItemInfo, ItemDatabaseGetBundleAcquireCostsCount, ItemDatabaseGetBundleId
