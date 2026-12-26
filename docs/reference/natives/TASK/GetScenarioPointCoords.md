---
name: GetScenarioPointCoords
kind: native
category: TASK
status: stable
confidence: verified
---

# GetScenarioPointCoords

Returns the coordinates of a scenario point. A missing point gives the zero vector.

```lua
GetScenarioPointCoords(scenarioPoint: Entity, positionOption: boolean = true): vector3
```

## Parameters

- `scenarioPoint` (Entity): Scenario point handle from a scenario search. Only the first 64-bit word is read.
- `positionOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

The coordinates of a scenario point. A missing point gives the zero vector.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. The option selects the coordinate calculation. A missing point gives (0, 0, 0). Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScenarioPointCoords(PlayerPedId()))
```
