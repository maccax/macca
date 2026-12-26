---
name: TaskGoToCoordWhileAimingAtCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGoToCoordWhileAimingAtCoord

Moves the ped towards one position while aiming at another.

```lua
TaskGoToCoordWhileAimingAtCoord(ped: Ped, destination: vector3, aimPosition: vector3, moveBlendRatio: number, stopDistance: number, mode: integer, aimFlags: uint32, optionA: integer, destinationEntity: Entity): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `aimPosition` (vector3): World position used for aiming.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.
- `stopDistance` (number): Distance from the destination at which to stop.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `aimFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `destinationEntity` (Entity): Reference for a relative destination. Zero keeps the destination in world coordinates.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard' walks to one place and aims at another
local function advance(guard, place, target)
    TaskGoToCoordWhileAimingAtCoord(guard, place, target, 1.0, 1.0, 0, 0, 0, 0)
end
```
