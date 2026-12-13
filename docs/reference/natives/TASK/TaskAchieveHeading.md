---
name: TaskAchieveHeading
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskAchieveHeading

Tells the ped to turn to a specified heading.

```lua
TaskAchieveHeading(ped: Ped, heading: number, timeoutMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `heading` (number): Target heading in the game's angular convention, in radians.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds. Observed values include 0.

## Returns

No return value.

## Notes

Client only.
