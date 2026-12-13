---
name: DoesScenarioPointExist
kind: native
category: TASK
status: experimental
confidence: strong
---

# DoesScenarioPointExist

Checks whether the scenario point still exists.

```lua
DoesScenarioPointExist(scenarioPoint: ScenarioPoint): boolean
```

## Parameters

- `scenarioPoint` (ScenarioPoint): Opaque reference returned by a scenario-point lookup. Keep the complete reference.

## Returns

true if the scenario point still exists, otherwise false.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Use a scenario-point reference obtained from a scenario lookup. A missing point gives false.
