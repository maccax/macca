---
name: SetEntityAngularVelocity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityAngularVelocity

Sets the angular velocity of a dynamic entity.

```lua
SetEntityAngularVelocity(entity: Entity, angularVelocity: vector3): void
```

## Parameters

- `entity` (Entity): Entity to resolve.
- `angularVelocity` (vector3): Angular velocity vector, unit not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the car you are in spins on itself
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then SetEntityAngularVelocity(car, vector3(0.0, 0.0, 3.0)) end
```
