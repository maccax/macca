---
name: ItemDatabaseLocalizationGetNumLabelTypes
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseLocalizationGetNumLabelTypes

Counts the localization label types attached to an item.

```lua
ItemDatabaseLocalizationGetNumLabelTypes(itemHash: Hash, reserved: integer = 0): uint32
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

Number of distinct label-type entries for this item, from 0 through 65535. A missing definition returns zero.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseLocalizationGetNumLabelTypes(itemHash))
```

See also: ItemDatabaseLocalizationGetType, ItemDatabaseLocalizationGetValue, ItemDatabaseLocalizationGetNumValues
