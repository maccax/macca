---
name: ItemDatabaseFillOutItemInfo
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseFillOutItemInfo

Copies the basic catalogue fields of an item into an output record.

```lua
ItemDatabaseFillOutItemInfo(itemHash: Hash, reserved: integer = 0): (boolean, bytes[40])
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outItemInfo` (bytes[40]): Item key, category and other catalogue properties in 36 data bytes.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outItemInfo = ItemDatabaseFillOutItemInfo(itemHash)
print(success, outItemInfo)
```

See also: ItemDatabaseIsKeyValid, ItemDatabaseDoesItemHaveTag, ItemDatabaseFillOutItemByName
