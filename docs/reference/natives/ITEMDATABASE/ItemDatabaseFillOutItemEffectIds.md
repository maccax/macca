---
name: ItemDatabaseFillOutItemEffectIds
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseFillOutItemEffectIds

Collects the effect identifiers associated with an item.

```lua
ItemDatabaseFillOutItemEffectIds(itemHash: Hash, reserved: integer = 0): (boolean, bytes[8])
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outEffects` (bytes[8]): Destination for a game-managed list of effect identifiers.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outEffects = ItemDatabaseFillOutItemEffectIds(itemHash)
print(success, outEffects)
```

See also: ItemDatabaseFillOutItemEffectIdInfo
