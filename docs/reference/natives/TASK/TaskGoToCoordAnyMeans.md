---
name: TaskGoToCoordAnyMeans
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskGoToCoordAnyMeans

Directs the ped to reach a destination using available means of travel.

```lua
TaskGoToCoordAnyMeans(ped: Ped, destination: vector3, moveBlendRatio: number, vehicle: Vehicle, drivingStyle: uint32, range: number): void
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

Client only.
