---
name: TaskPause
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskPause

Inserts a timed pause into the ped's tasks.

```lua
TaskPause(ped: Ped, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskPause(PlayerPedId(), 2000)
```
