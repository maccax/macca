---
name: ItemDatabaseGetBundleId
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseGetBundleId

Resolves the bundle associated with an item key.

```lua
ItemDatabaseGetBundleId(itemHash: Hash, reserved: integer = 0): Hash
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

The bundle key associated with the item, or zero if it has no matching bundle.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseGetBundleId(itemHash))
```

See also: ItemDatabaseGetBundleAcquireCostsCount, ItemDatabaseGetBundleItemCount, ItemDatabaseGetBundleItemInfo
