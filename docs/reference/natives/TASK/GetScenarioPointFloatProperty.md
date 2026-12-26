---
name: GetScenarioPointFloatProperty
kind: native
category: TASK
status: experimental
confidence: verified
---

# GetScenarioPointFloatProperty

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a floating-point scenario point property. Falls back to a point or type default, then zero.

```lua
GetScenarioPointFloatProperty(scenarioRef: int64): number
```

## Parameters

- `scenarioRef` (int64): Full ID of an existing scenario point.

## Returns

Reads a floating-point scenario point property. Falls back to a point or type default, then zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetScenarioPointFloatProperty(scenarioRef)
```
