---
name: TaskGoToCoordAnyMeans
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGoToCoordAnyMeans

Directs the ped to reach a destination using available means of travel.

```lua
TaskGoToCoordAnyMeans(ped: Ped, destination: vector3, moveBlendRatio: number, vehicle: Vehicle, drivingStyle: uint32 = 1065091, range: number = -1): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait. Observed values include 1.0, 0.25, 1.5.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood. Observed values include 1065091.
- `range` (number): Range setting for this task. Special negative values may be task-specific. Observed values include -1.

## Returns

No return value.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 'ped' goes to this place, on foot (0: without a vehicle)
local function goTo(ped, place)
    TaskGoToCoordAnyMeans(ped, place, 1.0, 0)
end
```
