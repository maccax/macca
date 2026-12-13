---
name: ItemDatabaseIsKeyValid
kind: native
category: ITEMDATABASE
status: experimental
confidence: verified
---

# ItemDatabaseIsKeyValid

Checks for an item key in the item catalogue.

```lua
ItemDatabaseIsKeyValid(itemHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash. Observed literals include 0xD74179C5, 0x38AA25DF, 0xC3A087DC.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the key resolves to a definition in this catalogue.

## Notes

Client only.

See also: ItemDatabaseFillOutItemInfo, ItemDatabaseDoesItemHaveTag, ItemDatabaseFillOutItemByName
