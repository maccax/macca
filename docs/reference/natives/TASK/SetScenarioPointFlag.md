---
name: SetScenarioPointFlag
kind: native
category: TASK
status: stable
confidence: verified
---

# SetScenarioPointFlag

Changes one numbered flag on a scenario point.

```lua
SetScenarioPointFlag(scenarioPoint: Entity, flagIndex: integer, enabled: boolean): void
```

## Parameters

- `scenarioPoint` (Entity): Scenario point handle from a scenario search. Only the first 64-bit word is read.
- `flagIndex` (integer): Index of the individual behaviour flag to read or change. Observed values include 24, 8, 78, 92.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Use a flag index supported by the scenario point. The last argument sets or clears it. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- point: what FindScenarioOfTypeHash gave.
SetScenarioPointFlag(point, 24, true)
```
