---
name: IsScenarioPointFlagSet
kind: native
category: TASK
status: stable
confidence: verified
---

# IsScenarioPointFlagSet

Tests one numbered flag on a scenario point.

```lua
IsScenarioPointFlagSet(scenarioPoint: Entity, flagIndex: integer): boolean
```

## Parameters

- `scenarioPoint` (Entity): Scenario point handle from a scenario search. Only the first 64-bit word is read.
- `flagIndex` (integer): Index of the individual behaviour flag to read or change. Observed values include 84, 88, 24, 27, 65, 78.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. The flag number selects an individual bit. Use indices known for the scenario point type. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- point: what FindScenarioOfTypeHash gave.
print(IsScenarioPointFlagSet(point, 0))
```
