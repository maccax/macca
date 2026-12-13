---
name: ItemDatabaseLocalizationGetType
kind: native
category: ITEMDATABASE
status: experimental
confidence: verified
---

# ItemDatabaseLocalizationGetType

Reads the type key for one entry in an item’s localization list.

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

Client only.

See also: ItemDatabaseLocalizationGetNumLabelTypes, ItemDatabaseLocalizationGetValue, ItemDatabaseLocalizationGetNumValues
