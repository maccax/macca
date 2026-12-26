---
name: ShootSingleBulletBetweenCoordsIgnoreEntityNew
kind: native
category: MISC
status: stable
confidence: strong
---

# ShootSingleBulletBetweenCoordsIgnoreEntityNew

Requests a simulated shot with an entity exclusion and additional filtering switches.

```lua
ShootSingleBulletBetweenCoordsIgnoreEntityNew(start: vector3, destination: vector3, damage: integer, shotOption: boolean, weaponHash: Hash, owner: Entity, audible: boolean, speed: number, ignoreEntity: Entity, filterA: boolean, filterB: boolean, filterC: boolean, secondaryEntity: Entity): void
```

## Parameters

- `start` (vector3): Starting point in world coordinates.
- `destination` (vector3): Endpoint in world coordinates.
- `damage` (integer): Simulated damage magnitude associated with the shot.
- `shotOption` (boolean): Additional simulated shot switch. What it does is not known yet.
- `weaponHash` (Hash): 32-bit key selecting the simulated projectile or weapon type.
- `owner` (Entity): Ped credited with the shot. The lookup expects a valid ped.
- `audible` (boolean): Candidate switch for audible projectile effects.
- `speed` (number): Simulated projectile speed. Its physical unit and accepted bounds are not confirmed yet.
- `ignoreEntity` (Entity): Entity reference to exclude from the query or simulation, subject to confirmation for this variant.
- `filterA` (boolean): Independent filtering switch at this position. Its selection rule is not confirmed yet.
- `filterB` (boolean): Independent filtering switch at this position. Its selection rule is not confirmed yet.
- `filterC` (boolean): Independent filtering switch at this position. Its selection rule is not confirmed yet.
- `secondaryEntity` (Entity): Second entity resolved while processing the shot. It likely provides an extra filter.

## Returns

No return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a shot ahead of the player, that never hits them
local me = PlayerPedId()
local target = GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 20.0, 0.0))
ShootSingleBulletBetweenCoordsIgnoreEntityNew(GetEntityCoords(me), target, 10, true, 'weaponspec_pistol_service_default', me, true, 1.0, me, true, true, true, 0)
```
