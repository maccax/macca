---
name: ItemDatabaseFillOutItemEffectIdInfo
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# ItemDatabaseFillOutItemEffectIdInfo

Copies the definition of an individual item effect.

```lua
ItemDatabaseFillOutItemEffectIdInfo(effectHash: Hash, outEffectInfo: out<EffectInfo>, reserved: integer = 0): boolean
```

## Parameters

- `effectHash` (Hash): Identifier of one effect, as listed for an item.
- `outEffectInfo` (out<EffectInfo>): Writable individual effect definition, seven 32-bit words.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseFillOutItemEffectIdInfo requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: ItemDatabaseFillOutItemEffectIds
