---
name: SetScenarioPointActive
kind: native
category: TASK
status: stable
confidence: verified
---

# SetScenarioPointActive

Enables or disables one scenario point.

```lua
SetScenarioPointActive(scenarioPoint: int64, enabled: boolean): void
```

## Parameters

- `scenarioPoint` (int64): 64-bit identifier of an existing scenario point.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(scenarioPoint)
    SetScenarioPointActive(scenarioPoint, true)
end
```

See also: DeactivateScenarioPointsInArea, SetScenarioPointFloatProperty
