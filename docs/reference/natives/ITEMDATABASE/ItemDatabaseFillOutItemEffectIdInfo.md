---
name: ItemDatabaseFillOutItemEffectIdInfo
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseFillOutItemEffectIdInfo

Copies the definition of an individual item effect.

```lua
ItemDatabaseFillOutItemEffectIdInfo(effectHash: Hash, reserved: integer = 0): (boolean, bytes[32])
```

## Parameters

- `effectHash` (Hash): Identifier of one effect, as listed for an item.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outEffectInfo` (bytes[32]): Seven words describing the effect.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local success, outEffectInfo = ItemDatabaseFillOutItemEffectIdInfo(effectHash)
print(success, outEffectInfo)
```

See also: ItemDatabaseFillOutItemEffectIds
