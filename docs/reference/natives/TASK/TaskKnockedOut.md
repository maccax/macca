---
name: TaskKnockedOut
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskKnockedOut

Assigns a knocked-out state to the ped.

```lua
TaskKnockedOut(ped: Ped, durationMs: integer, optionA: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include 0, 10000, 25000, -1, 15000.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskKnockedOut(PlayerPedId(), 0, true)
```
