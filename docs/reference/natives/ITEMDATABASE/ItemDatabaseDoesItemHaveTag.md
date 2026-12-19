---
name: ItemDatabaseDoesItemHaveTag
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseDoesItemHaveTag

Tests membership in the tag list of an item.

```lua
ItemDatabaseDoesItemHaveTag(itemHash: Hash, tagHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `tagHash` (Hash): Tag to look for. Zero and 0xFFFFFFFF always fail. Observed literals include 0x3D627EF9, 0x207EC4AF, 0x3AA8CD12, 0x3BC4AC93, 0xE266A00F.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the item has the requested tag. A missing item or tag returns false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseDoesItemHaveTag(itemHash, tagHash))
```

See also: ItemDatabaseFillOutItemInfo, ItemDatabaseIsKeyValid, ItemDatabaseFillOutItemByName
