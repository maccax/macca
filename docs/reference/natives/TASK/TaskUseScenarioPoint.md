---
name: TaskUseScenarioPoint
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskUseScenarioPoint

Directs the ped to use a particular scenario point.

```lua
TaskUseScenarioPoint(ped: Ped, scenarioPoint: Entity, scenarioMode: integer, durationMs: integer, optionA: boolean, optionB: boolean, optionC: integer, optionD: boolean, blend: number, optionE: boolean = false, optionF: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioPoint` (Entity): Scenario point handle from a scenario search. Only the first 64-bit word is read.
- `scenarioMode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Seen in the game: 0.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionC` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet. Seen in the game: 0.
- `optionD` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `blend` (number): Blend setting for the transition. The scale depends on the task. Seen in the game: 0, -1.
- `optionE` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionF` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- 'ped' uses this place for 30 seconds
local function use(ped, point)
    TaskUseScenarioPoint(ped, point, 0, 30000, true, true, 0, true, 1.0)
end
```
