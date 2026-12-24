---
name: TaskStartScenarioAtPosition
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskStartScenarioAtPosition

Starts a scenario at a specified position and heading.

```lua
TaskStartScenarioAtPosition(ped: Ped, scenarioHash: Hash, position: vector3, heading: number, durationMs: integer, playIntro: boolean, warp: boolean, optionA: integer, blend: number, optionB: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioHash` (Hash): 32-bit identifier of a scenario type. Observed values include 0xAD5C9085, 878747052, 0xC439A401, 0xA98783F1, 1143020318.
- `position` (vector3): World position in x, y, z order.
- `heading` (number): Target heading in the game's angular convention, in degrees.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include 0, 30.
- `playIntro` (boolean): Requests the entry animation. Accepts true or false.
- `warp` (boolean): Requests immediate placement. Accepts true or false.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `blend` (number): Blend setting for the transition. The scale depends on the task. Observed values include 0, 0.5.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. The duration is in milliseconds. The scenario is identified by a 32-bit hash. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A scenario the game does not have is told once in the F8 console, with the line of the script. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- I go and lean on the wall over there
TaskStartScenarioAtPosition(PlayerPedId(), 'DPS_Lean_Wall_OnLeft', GetOffsetFromEntityInWorldCoords(PlayerPedId(), vector3(0.0, 3.0, 0.0)), 0.0, 0, true, false, 0, 0.5)
```
