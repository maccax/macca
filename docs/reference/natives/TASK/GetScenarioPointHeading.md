---
name: GetScenarioPointHeading
kind: native
category: TASK
status: stable
confidence: verified
---

# GetScenarioPointHeading

Returns the heading of the scenario point.

```lua
GetScenarioPointHeading(scenarioPoint: Entity, positionOption: boolean = true): number
```

## Parameters

- `scenarioPoint` (Entity): Scenario point handle from a scenario search. Only the first 64-bit word is read.
- `positionOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

The heading of the scenario point.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A heading goes from 0 to 360: 0 is north, 90 west.

## Example

```lua
print(GetScenarioPointHeading(PlayerPedId()))
```
