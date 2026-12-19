---
name: ItemDatabaseGetItemPriceModifiers
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseGetItemPriceModifiers

Copies the price modifiers attached to an item.

```lua
ItemDatabaseGetItemPriceModifiers(itemHash: Hash, reserved: integer = 0): (boolean, bytes[8])
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outModifiers` (bytes[8]): Price or cost modifier record. Its complete layout depends on the catalogue entry.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outModifiers = ItemDatabaseGetItemPriceModifiers(itemHash)
print(success, outModifiers)
```

See also: ItemDatabaseGetAwardUnlockFlagCount, ItemDatabaseGetAwardCostModifiers, ItemDatabaseFillOutBuyAwardAcquireCosts
