---
name: GetScenarioPointCollectableOverride
kind: native
category: TASK
status: experimental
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

Looks up an overriding collectible key on the scenario point. Returns zero if absent.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- scenarioPoint: scenario point ID
print(GetScenarioPointCollectableOverride(scenarioPoint))
```
