---
name: TaskClimbLadder
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskClimbLadder

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Assigns a ladder climbing task.

```lua
TaskClimbLadder(ped: Ped, speed: number, optionA: boolean, optionB: boolean, climbTuning: number, optionC: boolean, ladderData: bytes[16]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `climbTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.
- `optionC` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `ladderData` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use.
