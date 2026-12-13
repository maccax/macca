---
name: ItemDatabaseLocalizationGetValue
kind: native
category: ITEMDATABASE
status: experimental
confidence: verified
---

# ItemDatabaseLocalizationGetValue

Looks up one localization value key within a label type.

```lua
ItemDatabaseLocalizationGetValue(itemHash: Hash, labelType: Hash, valueIndex: integer, reserved: integer = 0): Hash
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `labelType` (Hash): Label type key returned for the item by ItemDatabaseLocalizationGetType. It selects the list to read.
- `valueIndex` (integer): Zero-based index below the value count for this item and label type. Observed literals include 0.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

A localization value key, or zero for a missing type or invalid index.

## Notes

Client only.

See also: ItemDatabaseLocalizationGetNumValues, ItemDatabaseLocalizationGetNumLabelTypes, ItemDatabaseLocalizationGetType
