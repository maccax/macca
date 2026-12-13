---
name: SetScenarioPointFlag25Inverted
kind: native
category: TASK
status: stable
confidence: guess
---

# SetScenarioPointFlag25Inverted

Writes the inverse of the supplied value to flag 25 on the scenario point.

```lua
SetScenarioPointFlag25Inverted(scenarioPoint: int64, value: boolean): void
```

## Parameters

- `scenarioPoint` (int64): 64-bit identifier of an existing scenario point.
- `value` (boolean): true clears flag 25, false sets it. Its gameplay effect is unknown.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(scenarioPoint, value)
    SetScenarioPointFlag25Inverted(scenarioPoint, value)
end
```

See also: SetScenarioPointFlag24, IsScenarioPointEligible
