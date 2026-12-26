---
name: TaskStandStill
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskStandStill

Keeps the ped standing still for the requested time.

```lua
TaskStandStill(ped: Ped, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Positive duration in milliseconds, or -1 to stand indefinitely. Seen in the game: -1, 10, 1000, 2000, 5000, 5500.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Use a positive number of milliseconds, or -1 for an indefinite standstill. Zero and values below -1 do not install the task. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- For two seconds.
TaskStandStill(PlayerPedId(), 2000)
```

See also: GetScriptTaskStatus, IsPedStill
