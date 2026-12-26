---
name: TaskGoToCoordAndAimAtHatedEntitiesNearCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGoToCoordAndAimAtHatedEntitiesNearCoord

Moves the ped to a destination while aiming at hostile entities near a second point.

```lua
TaskGoToCoordAndAimAtHatedEntitiesNearCoord(ped: Ped, destination: vector3, aimPosition: vector3, moveBlendRatio: number, radius: number, mode: integer, aimFlags: uint32, optionA: integer = 0): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `aimPosition` (vector3): World position used for aiming.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.
- `radius` (number): Radius of the relevant area in metres.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `aimFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard' goes to this place, and aims at the enemies around it
local function secure(guard, place)
    TaskGoToCoordAndAimAtHatedEntitiesNearCoord(guard, place, place, 2.0, 20.0, 0, 0)
end
```
