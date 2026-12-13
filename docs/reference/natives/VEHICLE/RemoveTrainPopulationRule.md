---
name: RemoveTrainPopulationRule
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# RemoveTrainPopulationRule

Removes a previously registered train population rule.

```lua
RemoveTrainPopulationRule(ruleId: integer): void
```

## Parameters

- `ruleId` (integer): Rule ID returned by AddTrainPopulationRule on success.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function discardRule(ruleId)
    if ruleId ~= -1 then RemoveTrainPopulationRule(ruleId) end
end
```

See also: GetMetroTrainRouteState, AddTrainPopulationRule
