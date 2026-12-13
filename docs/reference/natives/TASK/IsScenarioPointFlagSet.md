---
name: IsScenarioPointFlagSet
kind: native
category: TASK
status: experimental
confidence: probable
---

# IsScenarioPointFlagSet

Tests one numbered flag on a scenario point.

```lua
IsScenarioPointFlagSet(scenarioPoint: ScenarioPoint, flagIndex: integer): boolean
```

## Parameters

- `scenarioPoint` (ScenarioPoint): Opaque reference returned by a scenario-point lookup. Keep the complete reference.
- `flagIndex` (integer): Index of the individual behaviour flag to read or change. Observed values include 84, 88, 24, 27, 65, 78.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. The flag number selects an individual bit. Use indices known for the scenario point type.
