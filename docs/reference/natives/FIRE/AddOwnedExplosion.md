---
name: AddOwnedExplosion
kind: native
category: FIRE
status: stable
confidence: verified
---

# AddOwnedExplosion

Creates an explosion at a world position and attributes it to an entity.

```lua
AddOwnedExplosion(owner: Entity, position: vector3, explosionType: integer, damageScale: number, audible: boolean = true, invisible: boolean = false, shakeScale: number = 1.0): void
```

## Parameters

- `owner` (Entity): Existing world entity to credit with the explosion. A null owner suppresses this request.
- `position` (vector3): World coordinates in metres, in x, y, z order.
- `explosionType` (integer): Explosion type identifier. Use a type defined for this game version. The full creation list is not confirmed yet.
- `damageScale` (number): Explosion scale, interpreted as a damage multiplier. The effective range and zero behaviour are not confirmed yet.
- `audible` (boolean): Probable sound switch. true is the observed setting for an attributed explosion.
- `invisible` (boolean): Probable visual suppression switch. false is the observed setting for an attributed explosion.
- `shakeScale` (number): Probable camera shake scale. 1.0 is observed for ordinary and attributed explosions. Its limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddOwnedExplosion(PlayerPedId(), GetEntityCoords(PlayerPedId()), 0, 1.0)
```

See also: AddExplosion, AddExplosionWithUserVfx, IsExplosionInSphere
