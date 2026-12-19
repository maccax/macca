---
name: ItemDatabaseGetAwardCostModifiers
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseGetAwardCostModifiers

Copies the cost modifiers attached to an award.

```lua
ItemDatabaseGetAwardCostModifiers(awardHash: Hash, reserved: integer = 0): (boolean, bytes[8])
```

## Parameters

- `awardHash` (Hash): Catalogue key of the award being queried.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outModifiers` (bytes[8]): Price or cost modifier record. Its complete layout depends on the catalogue entry.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outModifiers = ItemDatabaseGetAwardCostModifiers(awardHash)
print(success, outModifiers)
```

See also: ItemDatabaseGetAwardUnlockFlagCount, ItemDatabaseGetItemPriceModifiers, ItemDatabaseFillOutBuyAwardAcquireCosts
