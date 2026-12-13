---
name: TaskGoToCoordAndAimAtHatedEntitiesNearCoord
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskGoToCoordAndAimAtHatedEntitiesNearCoord

Moves the ped to a destination while aiming at hostile entities near a second point.

```lua
TaskGoToCoordAndAimAtHatedEntitiesNearCoord(ped: Ped, destination: vector3, aimPosition: vector3, moveBlendRatio: number, radius: number, mode: integer, aimFlags: uint32, optionA: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `aimPosition` (vector3): World position used for aiming.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.
- `radius` (number): Radius of the relevant area in world distance units.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `aimFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.

## Returns

No return value.

## Notes

Client only.
