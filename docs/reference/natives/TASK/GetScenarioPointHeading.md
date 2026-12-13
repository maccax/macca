---
name: GetScenarioPointHeading
kind: native
category: TASK
status: experimental
confidence: probable
---

# GetScenarioPointHeading

Returns the heading of the scenario point.

```lua
GetScenarioPointHeading(scenarioPoint: ScenarioPoint, positionOption: boolean): number
```

## Parameters

- `scenarioPoint` (ScenarioPoint): Opaque reference returned by a scenario-point lookup. Keep the complete reference.
- `positionOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

The heading of the scenario point.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation.
