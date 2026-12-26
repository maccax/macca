---
name: TaskGoToCoordAnyMeansExtraParams
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGoToCoordAnyMeansExtraParams

Assigns travel by available means with extra route settings.

```lua
TaskGoToCoordAnyMeansExtraParams(ped: Ped, destination: vector3, moveBlendRatio: number, vehicle: Vehicle, drivingStyle: uint32, range: number, approachDistance: number, routeTuning: number, mode: integer, extraTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `range` (number): Range setting for this task. Special negative values may be task-specific.
- `approachDistance` (number): Distance setting for the final approach. Its switching condition is not confirmed yet.
- `routeTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `extraTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' goes to this place, on foot (0: without a vehicle)
local function goTo(ped, place)
    TaskGoToCoordAnyMeansExtraParams(ped, place, 1.0, 0, 1065091, -1.0, 1.0, 1.0, 0, 1.0)
end
```
