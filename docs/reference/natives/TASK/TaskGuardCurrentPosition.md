---
name: TaskGuardCurrentPosition
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskGuardCurrentPosition

Assigns the ped to guard its current position.

```lua
TaskGuardCurrentPosition(ped: Ped, radius: number, guardTuning: number, optionA: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `radius` (number): Radius of the relevant area in world distance units. Observed values include 0.
- `guardTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include 3.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
