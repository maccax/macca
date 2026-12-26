---
name: AddExplosionWithUserVfx
kind: native
category: FIRE
status: stable
confidence: strong
---

# AddExplosionWithUserVfx

Creates an explosion with a caller-selected visual effect.

```lua
AddExplosionWithUserVfx(position: vector3, explosionType: integer, effectId: uint32, damageScale: number, audible: boolean, invisible: boolean, shakeScale: number): void
```

## Parameters

- `position` (vector3): World coordinates in metres, in x, y, z order.
- `explosionType` (integer): Explosion type identifier. Use a type defined for this game version. The full creation list is not confirmed yet.
- `effectId` (uint32): Visual effect identifier for the explosion. Its naming scheme and allowed identifiers are not confirmed yet.
- `damageScale` (number): Explosion scale, interpreted as a damage multiplier. The effective range and zero behaviour are not confirmed yet.
- `audible` (boolean): Probable sound switch. true is the observed setting for an attributed explosion.
- `invisible` (boolean): Probable visual suppression switch. false is the observed setting for an attributed explosion.
- `shakeScale` (number): Probable camera shake scale. 1.0 is observed for ordinary and attributed explosions. Its limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Type 26 has a separate processing path. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddExplosionWithUserVfx(GetEntityCoords(PlayerPedId()), 0, 0, 1.0, true, true, 1.0)
```

See also: AddOwnedExplosion, AddExplosion, IsExplosionInSphere
