---
name: DoesScenarioGroupExist
kind: native
category: TASK
status: stable
confidence: probable
---

# DoesScenarioGroupExist

Checks whether the named scenario group exists.

```lua
DoesScenarioGroupExist(groupHash: Hash): boolean
```

## Parameters

- `groupHash` (Hash): Name or hash of the desired group.

## Returns

true if the named scenario group exists, otherwise false.

## Notes

Client only.

## Example

```lua
local function enableGroup(groupHash)
    if DoesScenarioGroupExist(groupHash) then SetScenarioGroupEnabled(groupHash, true) end
end
```

See also: SetScenarioGroupEnabled, GetScenarioPointType
