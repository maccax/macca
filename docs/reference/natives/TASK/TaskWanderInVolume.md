---
name: TaskWanderInVolume
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskWanderInVolume

Lets the ped wander within a specified volume.

```lua
TaskWanderInVolume(ped: Ped, volumeId: integer, wanderTuning: number, pauseTuning: number, optionA: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `volumeId` (integer): Identifier of the volume to wander inside.
- `wanderTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.
- `pauseTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
