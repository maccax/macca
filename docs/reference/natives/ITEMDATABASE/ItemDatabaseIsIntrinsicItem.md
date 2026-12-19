---
name: ItemDatabaseIsIntrinsicItem
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseIsIntrinsicItem

Reads the intrinsic-item flag from the catalogue.

```lua
ItemDatabaseIsIntrinsicItem(itemHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the item exists and its intrinsic flag is set.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseIsIntrinsicItem(itemHash))
```
