---
name: AddExplosion
kind: native
category: FIRE
status: stable
confidence: verified
---

# AddExplosion

Creates an explosion at a world position.

```lua
AddExplosion(position: vector3, explosionType: integer, damageScale: number, audible: boolean, invisible: boolean, shakeScale: number = 1.0): void
```

## Parameters

- `position` (vector3): World coordinates in metres, in x, y, z order.
- `explosionType` (integer): Explosion type identifier. Use a type defined for this game version. The full creation list is unconfirmed.
- `damageScale` (number): Explosion scale, interpreted as a damage multiplier. The effective range and zero behaviour are unconfirmed.
- `audible` (boolean): Probable sound switch. true is the observed setting for an attributed explosion.
- `invisible` (boolean): Probable visual suppression switch. false is the observed setting for an attributed explosion.
- `shakeScale` (number): Probable camera shake scale. 1.0 is observed for ordinary and attributed explosions. Its limits are unconfirmed.

## Returns

No return value.

## Notes

Client only. Type 13 has a distinct effect path. Type 55 is also used. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddExplosion(GetEntityCoords(PlayerPedId()), 0, 1.0, true, true)
```

See also: AddOwnedExplosion, AddExplosionWithUserVfx, IsExplosionInSphere
