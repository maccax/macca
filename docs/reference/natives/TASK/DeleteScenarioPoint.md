---
name: DeleteScenarioPoint
kind: native
category: TASK
status: experimental
confidence: guess
---

# DeleteScenarioPoint

Removes a scenario point managed by the script.

```lua
DeleteScenarioPoint(scenarioRef: inout<ScenarioPoint>): void
```

## Parameters

- `scenarioRef` (inout<ScenarioPoint>): Reference storage for a scenario point owned by the script.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout.

## Example

```lua
-- DeleteScenarioPoint requires a typed binding for reference arguments.
```
