---
name: ItemDatabaseIsBundleValid
kind: native
category: ITEMDATABASE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseIsBundleValid(bundleHash))
```

See also: ItemDatabaseGetBundleId, ItemDatabaseGetBundleAcquireCostsCount, ItemDatabaseGetBundleItemCount
