---
name: TaskGuardAssignedDefensiveArea
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskGuardAssignedDefensiveArea

Assigns the ped to guard a designated defensive area.

```lua
TaskGuardAssignedDefensiveArea(ped: Ped, position: vector3, radius: number, guardTuning: number, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in world distance units. Observed values include 0.
- `guardTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include 0, 5.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include -1.

## Returns

No return value.

## Notes

Client only. The area can be specified by a world position.
