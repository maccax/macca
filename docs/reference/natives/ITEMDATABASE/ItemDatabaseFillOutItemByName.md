---
name: ItemDatabaseFillOutItemByName
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseFillOutItemByName

Builds the detailed catalogue record for an item name hash.

```lua
ItemDatabaseFillOutItemByName(itemHash: Hash, reserved: integer = 0): (boolean, bytes[88])
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outItemDetails` (bytes[88]): Full record, related lists and display data.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outItemDetails = ItemDatabaseFillOutItemByName(itemHash)
print(success, outItemDetails)
```

See also: ItemDatabaseDoesItemHaveTag, ItemDatabaseFillOutItemInfo, ItemDatabaseIsKeyValid
