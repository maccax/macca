---
name: TaskGoToCoordWhileAimingAtEntity
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGoToCoordWhileAimingAtEntity

Moves to a point while aiming at a moving entity.

```lua
TaskGoToCoordWhileAimingAtEntity(ped: Ped, destination: vector3, aimAt: Entity, moveBlendRatio: number, stopDistance: number, mode: integer, aimFlags: uint32, aimOption: integer, destinationEntity: Entity): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `destination` (vector3): Point to reach, relative to the destination entity when supplied.
- `aimAt` (Entity): Entity to aim at.
- `moveBlendRatio` (number): Requested movement blend ratio.
- `stopDistance` (number): Requested stopping distance.
- `mode` (integer): Task mode. Use a known valid value.
- `aimFlags` (uint32): Aiming flags. The mask 64 is tested.
- `aimOption` (integer): Integer aiming option. Exact effect unknown.
- `destinationEntity` (Entity): Reference entity for the destination, or zero for world coordinates.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard' walks to this place and aims at the player
local function advance(guard, place)
    TaskGoToCoordWhileAimingAtEntity(guard, place, PlayerPedId(), 1.0, 1.0, 0, 0, 0, 0)
end
```
