---
name: GetEntityRotationVelocity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityRotationVelocity

Returns angular velocity in world axes, or a zero vector without physics data.

```lua
GetEntityRotationVelocity(entity: Entity): vector3
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

Angular velocity in radians per second, as in the previous game, or a zero vector without physics data.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then print(GetEntityRotationVelocity(car).z) end -- how fast it spins
```
