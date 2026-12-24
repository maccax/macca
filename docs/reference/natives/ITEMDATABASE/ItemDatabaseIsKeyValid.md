---
name: ItemDatabaseIsKeyValid
kind: native
category: ITEMDATABASE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ItemDatabaseIsKeyValid('weaponspec_pistol_service_default')) -- true
```

See also: ItemDatabaseFillOutItemInfo, ItemDatabaseDoesItemHaveTag, ItemDatabaseFillOutItemByName
