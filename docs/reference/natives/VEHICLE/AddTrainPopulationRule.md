---
name: AddTrainPopulationRule
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# AddTrainPopulationRule

Registers a rule with the train population system.

```lua
AddTrainPopulationRule(ruleData: bytes[64]): integer
```

## Parameters

- `ruleData` (bytes[64]): 64-byte train rule descriptor. The spatial fields depend on the rule mode (0 to 13).

## Returns

The registered train population rule ID, or -1 on failure.

## Notes

Client only. The rule registry has 16 slots. No public constructor for its binary descriptor was identified.

## Example

```lua
local function registerRule(ruleData)
    local id = AddTrainPopulationRule(ruleData)
    if id ~= -1 then return id end
end
```

See also: RemoveTrainPopulationRule, CanSpawnTrainConsist
