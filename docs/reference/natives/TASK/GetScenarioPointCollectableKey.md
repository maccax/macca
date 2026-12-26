---
name: GetScenarioPointCollectableKey
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetScenarioPointCollectableKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a scenario point's base collectible key, or zero.

```lua
GetScenarioPointCollectableKey(scenarioPoint: int64): integer
```

## Parameters

- `scenarioPoint` (int64): Scenario point ID.

## Returns

Reads a scenario point's base collectible key, or zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- scenarioPoint: scenario point ID
print(GetScenarioPointCollectableKey(scenarioPoint))
```
