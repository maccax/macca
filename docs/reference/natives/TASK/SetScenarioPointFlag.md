---
name: SetScenarioPointFlag
kind: native
category: TASK
status: experimental
confidence: probable
---

# SetScenarioPointFlag

Changes one numbered flag on a scenario point.

```lua
SetScenarioPointFlag(scenarioPoint: ScenarioPoint, flagIndex: integer, enabled: boolean): void
```

## Parameters

- `scenarioPoint` (ScenarioPoint): Opaque reference returned by a scenario-point lookup. Keep the complete reference.
- `flagIndex` (integer): Index of the individual behaviour flag to read or change. Observed values include 24, 8, 78, 92.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Use a flag index supported by the scenario point. The last argument sets or clears it.
