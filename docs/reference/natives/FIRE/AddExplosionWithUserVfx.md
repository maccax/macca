---
name: AddExplosionWithUserVfx
kind: native
category: FIRE
status: experimental
confidence: probable
---

# AddExplosionWithUserVfx

Creates an explosion with a caller-selected visual effect.

```lua
AddExplosionWithUserVfx(position: vector3, explosionType: integer, effectId: uint32, damageScale: number, audible: boolean, invisible: boolean, shakeScale: number): void
```

## Parameters

- `position` (vector3): World coordinates in metres, in x, y, z order.
- `explosionType` (integer): Explosion type identifier. Use a type defined for this game version. The full creation list is unconfirmed.
- `effectId` (uint32): Visual effect identifier for the explosion. Its naming scheme and allowed identifiers are unconfirmed.
- `damageScale` (number): Explosion scale, interpreted as a damage multiplier. The effective range and zero behaviour are unconfirmed.
- `audible` (boolean): Probable sound switch. true is the observed setting for an attributed explosion.
- `invisible` (boolean): Probable visual suppression switch. false is the observed setting for an attributed explosion.
- `shakeScale` (number): Probable camera shake scale. 1.0 is observed for ordinary and attributed explosions. Its limits are unconfirmed.

## Returns

No return value.

## Notes

Experimental client call. Type 26 has a separate processing path.

See also: AddOwnedExplosion, AddExplosion, IsExplosionInSphere
