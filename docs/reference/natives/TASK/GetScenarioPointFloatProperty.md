---
name: GetScenarioPointFloatProperty
kind: native
category: TASK
status: stable
confidence: verified
---

# GetScenarioPointFloatProperty

Reads a floating-point scenario point property. Falls back to a point or type default, then zero.

```lua
GetScenarioPointFloatProperty(scenarioRef: int64): number
```

## Parameters

- `scenarioRef` (int64): Full ID of an existing scenario point.

## Returns

The floating-point property value, falling back to a point or type default, then 0.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScenarioPointFloatProperty(0))
```
