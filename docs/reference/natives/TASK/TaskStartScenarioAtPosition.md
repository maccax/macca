---
name: TaskStartScenarioAtPosition
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskStartScenarioAtPosition

Starts a scenario at a specified position and heading.

```lua
TaskStartScenarioAtPosition(ped: Ped, scenarioHash: Hash, position: vector3, heading: number, durationMs: integer, playIntro: boolean, warp: boolean, optionA: integer, blend: number, optionB: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioHash` (Hash): 32-bit identifier of a scenario type. Observed values include 0xAD5C9085, 878747052, 0xC439A401, 0xA98783F1, 1143020318.
- `position` (vector3): World position in x, y, z order.
- `heading` (number): Target heading in the game's angular convention, in radians.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include 0, 30.
- `playIntro` (boolean): Requests the entry animation. Accepts true or false.
- `warp` (boolean): Requests immediate placement. Accepts true or false.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `blend` (number): Blend setting for the transition. The scale depends on the task. Observed values include 0, 0.5.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. The duration is in milliseconds. The scenario is identified by a 32-bit hash.
