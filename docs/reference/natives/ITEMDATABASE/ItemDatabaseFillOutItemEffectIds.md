---
name: ItemDatabaseFillOutItemEffectIds
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutItemEffectIds

Collects the effect identifiers associated with an item.

```lua
ItemDatabaseFillOutItemEffectIds(itemHash: Hash, outEffects: out<EffectList>, reserved: integer = 0): boolean
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `outEffects` (out<EffectList>): Destination for a game-managed list of effect identifiers.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutItemEffectIds requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseFillOutItemEffectIdInfo
