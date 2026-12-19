---
name: TaskKnockedOutSetDuration
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskKnockedOutSetDuration

Changes the duration of the ped's knocked-out task.

```lua
TaskKnockedOutSetDuration(ped: Ped, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskKnockedOutSetDuration(PlayerPedId(), 0)
```
