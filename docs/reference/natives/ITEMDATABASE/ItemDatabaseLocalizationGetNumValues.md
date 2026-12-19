---
name: ItemDatabaseLocalizationGetNumValues
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseLocalizationGetNumValues

Counts the localized values under an item's label type.

```lua
ItemDatabaseLocalizationGetNumValues(itemHash: Hash, labelType: Hash, reserved: integer = 0): uint32
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `labelType` (Hash): Label type key returned for the item by ItemDatabaseLocalizationGetType. It selects the list to read.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Number of values for that label type, from 0 through 65535. Zero if the type is missing.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseLocalizationGetNumValues(itemHash, labelType))
```

See also: ItemDatabaseLocalizationGetValue, ItemDatabaseLocalizationGetNumLabelTypes, ItemDatabaseLocalizationGetType
