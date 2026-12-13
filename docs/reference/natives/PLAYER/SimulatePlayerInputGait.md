---
name: SimulatePlayerInputGait
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SimulatePlayerInputGait

Simulates movement input at a specified speed and heading.

```lua
SimulatePlayerInputGait(player: uint32, speed: number, durationMs: integer, heading: number, gaitOptionA: boolean, gaitOptionB: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `speed` (number): Movement speed used by this calculation or simulated input. The unit is unconfirmed.
- `durationMs` (integer): Duration in milliseconds.
- `heading` (number): Desired heading. Units depend on the movement operation.
- `gaitOptionA` (boolean): Additional gait a switch. The effect of each state is unresolved.
- `gaitOptionB` (boolean): Additional gait b switch. The effect of each state is unresolved. Observed values include false.

## Returns

No return value.

## Notes

Experimental.

See also: GetPlayerIndex
