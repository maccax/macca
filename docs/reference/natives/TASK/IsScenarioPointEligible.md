---
name: IsScenarioPointEligible
kind: native
category: TASK
status: stable
confidence: probable
---

# IsScenarioPointEligible

Checks whether the scenario point is eligible for use, taking its group into account.

```lua
IsScenarioPointEligible(scenarioPoint: int64): boolean
```

## Parameters

- `scenarioPoint` (int64): 64-bit identifier of an existing scenario point.

## Returns

true if the scenario point is eligible for use, taking its group into account, otherwise false.

## Notes

Client only.

## Example

```lua
local function query(scenarioPoint)
    return IsScenarioPointEligible(scenarioPoint)
end
```

See also: SetScenarioPointFlag25Inverted, SetScenarioGroupEnabled
