---
name: SetEntityVelocity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityVelocity

Sets the entity's world velocity in metres per second.

```lua
SetEntityVelocity(entity: Entity, velocity: vector3): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `velocity` (vector3): World-space velocity along x, y and z in metres per second.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. In metres per second. Checked in game on 19/12/2026: repeated every tick for 3 s at 20 m/s, a car covers 60 m. SetEntityRotation erases it: give the velocity after the rotation. Do not give back every tick the vertical speed you just read: gravity is added each time (from -19 to -53 m/s in a few seconds on a flat road, 20/12/2026). Limit z, or write nothing when nothing changes. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- a car launched forward at 20 m/s
local car = GetVehiclePedIsUsing(PlayerPedId())
SetEntityVelocity(car, GetEntityForwardVector(car) * 20.0)
```

See also: GetEntityVelocity, SetEntityRotation, GetEntitySpeed, GetEntityForwardVector
