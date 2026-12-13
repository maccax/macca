---
name: TaskUseScenarioPoint
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskUseScenarioPoint

Directs the ped to use a particular scenario point.

```lua
TaskUseScenarioPoint(ped: Ped, scenarioPoint: ScenarioPoint, scenarioMode: integer, durationMs: integer, optionA: boolean, optionB: boolean, optionC: integer, optionD: boolean, blend: number, optionE: boolean, optionF: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioPoint` (ScenarioPoint): Opaque reference returned by a scenario-point lookup. Keep the complete reference.
- `scenarioMode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include 0.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionC` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed. Observed values include 0.
- `optionD` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `blend` (number): Blend setting for the transition. The scale depends on the task. Observed values include 0, -1.
- `optionE` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionF` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation.
