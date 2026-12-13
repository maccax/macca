---
name: SetScenarioPointFlag24
kind: native
category: TASK
status: stable
confidence: guess
---

# SetScenarioPointFlag24

Sets flag 24 on the scenario point.

```lua
SetScenarioPointFlag24(scenarioPoint: int64, value: boolean): void
```

## Parameters

- `scenarioPoint` (int64): 64-bit identifier of an existing scenario point.
- `value` (boolean): true sets flag 24, false clears it. Its gameplay effect is unknown.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(scenarioPoint, value)
    SetScenarioPointFlag24(scenarioPoint, value)
end
```

See also: SetScenarioPointFlag27Inverted, SetScenarioPointFlag25Inverted
