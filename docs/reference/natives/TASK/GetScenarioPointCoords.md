---
name: GetScenarioPointCoords
kind: native
category: TASK
status: experimental
confidence: probable
---

# GetScenarioPointCoords

Returns the coordinates of a scenario point. A missing point gives the zero vector.

```lua
GetScenarioPointCoords(scenarioPoint: ScenarioPoint, positionOption: boolean): vector3
```

## Parameters

- `scenarioPoint` (ScenarioPoint): Opaque reference returned by a scenario-point lookup. Keep the complete reference.
- `positionOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

The coordinates of a scenario point. A missing point gives the zero vector.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. The option selects the coordinate calculation. A missing point gives (0, 0, 0).
