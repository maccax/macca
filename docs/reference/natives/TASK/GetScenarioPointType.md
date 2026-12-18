---
name: GetScenarioPointType
kind: native
category: TASK
status: stable
confidence: probable
---

# GetScenarioPointType

Returns the type code of the scenario point, or 0 if absent.

```lua
GetScenarioPointType(scenarioPoint: int64): integer
```

## Parameters

- `scenarioPoint` (int64): 64-bit identifier of an existing scenario point.

## Returns

The type code of the scenario point, or 0 if absent.

## Notes

Client only.

## Example

```lua
local function query(scenarioPoint)
    return GetScenarioPointType(scenarioPoint)
end
```

See also: DoesScenarioGroupExistHash, IsPedUsingScenarioHash
