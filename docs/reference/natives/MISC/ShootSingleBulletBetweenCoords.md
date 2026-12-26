---
name: ShootSingleBulletBetweenCoords
kind: native
category: MISC
status: stable
confidence: strong
---

# ShootSingleBulletBetweenCoords

Requests a simulated shot between two world coordinates.

```lua
ShootSingleBulletBetweenCoords(start: vector3, destination: vector3, damage: integer, shotOption: boolean, weaponHash: Hash, owner: Entity, audible: boolean, speed: number, shotFlag: boolean): void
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
- `shotFlag` (boolean): Additional simulated shot switch. What it does is not known yet.

## Returns

No return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. While the player plays a gesture with the whole body (without overlay), the weapon aims but fires nothing: this native fires in its place (seen in game on 24/12/2026).

## Example

```lua
-- a shot straight down, ten metres in front of the player
local me = PlayerPedId()
local target = GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 10.0, -1.0))
ShootSingleBulletBetweenCoords(target + vector3(0.0, 0.0, 3.0), target, 10, true, 'weaponspec_pistol_service_default', me, true, 1.0, true)
```
