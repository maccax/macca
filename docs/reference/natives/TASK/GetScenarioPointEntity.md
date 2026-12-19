---
name: GetScenarioPointEntity
kind: native
category: TASK
status: stable
confidence: verified
---

# GetScenarioPointEntity

Returns the entity associated with the scenario point.

```lua
GetScenarioPointEntity(scenarioPoint: Entity): Entity
```

## Parameters

- `scenarioPoint` (Entity): Scenario point handle from a scenario search. Only the first 64-bit word is read.

## Returns

The entity associated with the scenario point.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScenarioPointEntity(PlayerPedId()))
```
