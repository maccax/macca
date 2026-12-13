---
name: SetScenarioPointFloatProperty
kind: native
category: TASK
status: stable
confidence: guess
---

# SetScenarioPointFloatProperty

Sets a floating-point property of a scenario point.

```lua
SetScenarioPointFloatProperty(scenarioPoint: int64, value: number): void
```

## Parameters

- `scenarioPoint` (int64): 64-bit identifier of an existing scenario point.
- `value` (number): Floating-point property value. Its units and useful range are unknown.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(scenarioPoint, value)
    SetScenarioPointFloatProperty(scenarioPoint, value)
end
```

See also: SetScenarioPointActive, SetScenarioPointFlag27Inverted
