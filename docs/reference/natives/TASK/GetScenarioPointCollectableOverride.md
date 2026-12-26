---
name: GetScenarioPointCollectableOverride
kind: native
category: TASK
status: stable
confidence: strong
---

# GetScenarioPointCollectableOverride

Looks up an overriding collectible key on the scenario point. Returns zero if absent.

```lua
GetScenarioPointCollectableOverride(scenarioPoint: int64): integer
```

## Parameters

- `scenarioPoint` (int64): Scenario point ID.

## Returns

The scenario point's override key for the collectible, or 0 if absent.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScenarioPointCollectableOverride(0))
```
