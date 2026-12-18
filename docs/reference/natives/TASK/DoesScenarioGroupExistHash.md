---
name: DoesScenarioGroupExistHash
kind: native
category: TASK
status: stable
confidence: probable
---

# DoesScenarioGroupExistHash

Checks whether the named scenario group exists.

```lua
DoesScenarioGroupExistHash(groupHash: Hash): boolean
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
    if DoesScenarioGroupExistHash(groupHash) then SetScenarioGroupEnabledHash(groupHash, true) end
end
```

See also: SetScenarioGroupEnabledHash, GetScenarioPointType
