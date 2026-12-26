---
name: TaskStartScenarioInPlace2
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskStartScenarioInPlace2

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Starts a scenario in place using a point and additional scenario data.

```lua
TaskStartScenarioInPlace2(ped: Ped, scenarioPoint: ScenarioPoint, scenarioData: record reference, durationMs: integer, optionA: boolean, blend: number, optionB: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioPoint` (ScenarioPoint): Opaque reference returned by a scenario-point lookup. Keep the complete reference.
- `scenarioData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `blend` (number): Blend setting for the transition. The scale depends on the task.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation.

## Example

```lua
-- TaskStartScenarioInPlace2 requires a typed binding for reference arguments.
```
