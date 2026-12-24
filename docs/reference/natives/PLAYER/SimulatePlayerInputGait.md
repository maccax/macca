---
name: SimulatePlayerInputGait
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SimulatePlayerInputGait

Simulates movement input at a specified speed and heading.

```lua
SimulatePlayerInputGait(player: uint32, speed: number, durationMs: integer, heading: number, gaitOptionA: boolean = false, gaitOptionB: boolean = false): void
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
SimulatePlayerInputGait(PlayerId(), 1.0, 2000, 1.0, true)
```

See also: GetPlayerIndex
