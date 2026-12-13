---
name: GetScenarioPointEntity
kind: native
category: TASK
status: experimental
confidence: probable
---

# GetScenarioPointEntity

Returns the entity associated with the scenario point.

```lua
GetScenarioPointEntity(scenarioPoint: ScenarioPoint): Entity
```

## Parameters

- `scenarioPoint` (ScenarioPoint): Opaque reference returned by a scenario-point lookup. Keep the complete reference.

## Returns

The entity associated with the scenario point.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation.
