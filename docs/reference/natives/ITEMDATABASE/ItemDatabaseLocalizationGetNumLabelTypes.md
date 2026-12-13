---
name: ItemDatabaseLocalizationGetNumLabelTypes
kind: native
category: ITEMDATABASE
status: experimental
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

Client only.

See also: ItemDatabaseLocalizationGetType, ItemDatabaseLocalizationGetValue, ItemDatabaseLocalizationGetNumValues
