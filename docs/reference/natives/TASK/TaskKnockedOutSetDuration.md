---
name: TaskKnockedOutSetDuration
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskKnockedOutSetDuration

Changes how long a ped stays knocked out. With 0, it gets up, with the gesture.

```lua
TaskKnockedOutSetDuration(ped: Ped, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order.
- `durationMs` (integer): The new duration, in milliseconds; 0 wakes them now.

## Returns

No return value.

## Notes

Client only. Checked in game on 22/12/2026 with 0: the player gets up in about two seconds; the other players see it. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
TaskKnockedOutSetDuration(PlayerPedId(), 0)
```

See also: TaskKnockedOut, WasPedKnockedOut
