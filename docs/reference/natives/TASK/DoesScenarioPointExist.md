---
name: DoesScenarioPointExist
kind: native
category: TASK
status: stable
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

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Use a scenario-point reference obtained from a scenario lookup. A missing point gives false. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesScenarioPointExist(scenarioPoint))
```
