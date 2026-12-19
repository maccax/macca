---
name: TaskGuardCurrentPosition
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGuardCurrentPosition

Assigns the ped to guard its current position.

```lua
TaskGuardCurrentPosition(ped: Ped, radius: number = 0, guardTuning: number = 3, optionA: boolean = true): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `radius` (number): Radius of the relevant area in world distance units. Observed values include 0.
- `guardTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include 3.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskGuardCurrentPosition(PlayerPedId())
```
