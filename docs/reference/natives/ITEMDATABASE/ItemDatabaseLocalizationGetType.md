---
name: ItemDatabaseLocalizationGetType
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseLocalizationGetType

Reads the type key for one entry in an item's localization list.

```lua
ItemDatabaseLocalizationGetType(itemHash: Hash, labelIndex: integer, reserved: integer = 0): Hash
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `labelIndex` (integer): Zero-based index below the number of label types for the item.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

The label type key at the requested index, or zero when unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseLocalizationGetType(itemHash, 0))
```

See also: ItemDatabaseLocalizationGetNumLabelTypes, ItemDatabaseLocalizationGetValue, ItemDatabaseLocalizationGetNumValues
