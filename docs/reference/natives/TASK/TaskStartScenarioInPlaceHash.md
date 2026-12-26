---
name: TaskStartScenarioInPlaceHash
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskStartScenarioInPlaceHash

Starts a scenario at the ped's current position.

```lua
TaskStartScenarioInPlaceHash(ped: Ped, scenarioHash: Hash, durationMs: integer, playIntro: boolean, scenarioFlags: uint32, blend: number, optionA: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioHash` (Hash): 32-bit identifier of a scenario type.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.
- `playIntro` (boolean): Requests the entry animation. Accepts true or false.
- `scenarioFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet.
- `blend` (number): Blend setting for the transition. The scale depends on the task. Seen in the game: -1, 1.0.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. The duration is expressed in milliseconds. A negative duration follows a separate path. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. A scenario the game does not have is told once in the F8 console, with the line of the script. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- the player leans on the wall on the left
TaskStartScenarioInPlaceHash(PlayerPedId(), 'DPS_Lean_Wall_OnLeft', -1, true, 0, -1.0)
```
