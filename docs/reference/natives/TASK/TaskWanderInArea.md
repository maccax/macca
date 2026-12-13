---
name: TaskWanderInArea
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskWanderInArea

Directs the ped to wander within an area.

```lua
TaskWanderInArea(ped: Ped, position: vector3, radius: number, wanderTuning: number, pauseTuning: number, wanderOption: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in world distance units.
- `wanderTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.
- `pauseTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.
- `wanderOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. The first wander timing or distance setting must be less than or equal to the second. Their individual units are unconfirmed.
