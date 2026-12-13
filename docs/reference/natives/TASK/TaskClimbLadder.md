---
name: TaskClimbLadder
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskClimbLadder

Assigns a ladder climbing task.

```lua
TaskClimbLadder(ped: Ped, speed: number, optionA: boolean, optionB: boolean, climbTuning: number, optionC: boolean, ladderData: bytes[16]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `climbTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.
- `optionC` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `ladderData` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use.

## Example

```lua
-- TaskClimbLadder requires a verified, initialised record.
```
