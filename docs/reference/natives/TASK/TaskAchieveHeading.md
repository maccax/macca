---
name: TaskAchieveHeading
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskAchieveHeading

Tells the ped to turn to a specified heading.

```lua
TaskAchieveHeading(ped: Ped, heading: number, timeoutMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `heading` (number): Target heading in the game's angular convention, in degrees.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds. Observed values include 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
TaskAchieveHeading(PlayerPedId(), 90.0, 0)
```
