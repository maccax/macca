---
name: TaskTurnToFaceClosestPed
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskTurnToFaceClosestPed

Turns the actor towards the closest ped.

```lua
TaskTurnToFaceClosestPed(ped: Ped, radius: number, turnTuning: number, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `radius` (number): Radius of the relevant area in world distance units.
- `turnTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.

## Returns

No return value.

## Notes

Client only.
