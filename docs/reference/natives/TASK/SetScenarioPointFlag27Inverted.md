---
name: SetScenarioPointFlag27Inverted
kind: native
category: TASK
status: stable
confidence: guess
---

# SetScenarioPointFlag27Inverted

Writes the inverse of the supplied value to flag 27 on the scenario point.

```lua
SetScenarioPointFlag27Inverted(scenarioPoint: int64, value: boolean): void
```

## Parameters

- `scenarioPoint` (int64): 64-bit identifier of an existing scenario point.
- `value` (boolean): true clears flag 27, false sets it. Its gameplay effect is unknown.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(scenarioPoint, value)
    SetScenarioPointFlag27Inverted(scenarioPoint, value)
end
```

See also: SetScenarioPointFloatProperty, SetScenarioPointFlag24
