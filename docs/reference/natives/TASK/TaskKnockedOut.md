---
name: TaskKnockedOut
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskKnockedOut

Knocks the ped out: it falls and lies there, alive, and the player's keys no longer move it.

```lua
TaskKnockedOut(ped: Ped, durationMs: integer, optionA: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order.
- `durationMs` (integer): How long, in milliseconds; -1 for no limit.
- `optionA` (boolean): Effect unknown. false in our tests.

## Returns

No return value.

## Notes

Client only. Checked in game on 22/12/2026, on the player; the other players see them lying in the same pose. Health falls to 5: give it back with SetEntityHealth a moment later. With 8 seconds, the player was still down after 13: wake them with TaskKnockedOutSetDuration(ped, 0), or at once with ClearPedTasksImmediately. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
TaskKnockedOut(PlayerPedId(), -1, false)
-- Later, to wake them:
TaskKnockedOutSetDuration(PlayerPedId(), 0)
```

See also: TaskKnockedOutSetDuration, WasPedKnockedOut, ResurrectPed
