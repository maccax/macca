---
name: ItemDatabaseGetItemPathset
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseGetItemPathset

Looks up the path-set key paired with an item and a path selector.

```lua
ItemDatabaseGetItemPathset(itemHash: Hash, pathKey: Hash, reserved: integer = 0): Hash
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash. Observed literals include 0x7C407083 (currency_cash).
- `pathKey` (Hash): Selector matched against the item's path entries. The name default hashes to 0xE4DF46D5.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

The associated path-set key, or 0 when no entry matches.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseGetItemPathset(itemHash, pathKey))
```
