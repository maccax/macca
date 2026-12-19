---
name: TaskTurnToFaceClosestPed
kind: native
category: TASK
status: stable
confidence: strong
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskTurnToFaceClosestPed(PlayerPedId(), 1.0, 1.0, 0)
```
