---
name: ApplyForceToEntity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# ApplyForceToEntity

Applies a force at an offset from the entity's origin.

```lua
ApplyForceToEntity(entity: Entity, forceType: integer, force: vector3, offset: vector3, component: integer = 0, localForce: boolean = false, offsetOption: boolean = true, scaleByMass: boolean = true, audioOption: boolean = false, scaleByTime: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `forceType` (integer): Force application mode. Units and the mode table depend on the simulation. Seen in the game: 3.
- `force` (vector3): Force or impulse components along x, y and z, interpreted according to forceType.
- `offset` (vector3): Displacement from the reference origin along its axes, in metres.
- `component` (integer): Index of the receiving physics component on the entity. Seen in the game: 0.
- `localForce` (boolean): True uses the entity's axes for the force vector. Seen in the game: 0.
- `offsetOption` (boolean): Offset handling switch. The precise frame is not confirmed yet. Seen in the game: 1.
- `scaleByMass` (boolean): Requests scaling of the force by the entity's mass. Seen in the game: 1.
- `audioOption` (boolean): Additional force effect switch. Its audio effect is not confirmed yet. Seen in the game: 0.
- `scaleByTime` (boolean): Requests time-dependent scaling. The scaling factor is not confirmed yet. Seen in the game: 0, 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the car you are in jumps
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then
    ApplyForceToEntity(car, 3, vector3(0.0, 0.0, 5.0), vector3(0.0, 0.0, 0.0), 0, false, true, true, false, false)
end
```

See also: GetOffsetFromEntityInWorldCoords, SetEntityNoCollisionEntity
