---
name: GetPedUsingScenarioPoint
kind: native
category: TASK
status: stable
confidence: strong
---

# GetPedUsingScenarioPoint

Returns the ped using a scenario point, or an empty reference.

```lua
GetPedUsingScenarioPoint(scenarioPoint: ScenarioPoint): Ped
```

## Parameters

- `scenarioPoint` (ScenarioPoint): Opaque reference returned by a scenario-point lookup. Keep the complete reference.

## Returns

The ped using a scenario point, or an empty reference.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedUsingScenarioPoint(scenarioPoint))
```
