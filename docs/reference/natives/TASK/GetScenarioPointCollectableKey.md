---
name: GetScenarioPointCollectableKey
kind: native
category: TASK
status: stable
confidence: strong
---

# GetScenarioPointCollectableKey

Reads a scenario point's base collectible key, or zero.

```lua
GetScenarioPointCollectableKey(scenarioPoint: int64): integer
```

## Parameters

- `scenarioPoint` (int64): Scenario point ID.

## Returns

The scenario point's base collectible key, or 0.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScenarioPointCollectableKey(0))
```
