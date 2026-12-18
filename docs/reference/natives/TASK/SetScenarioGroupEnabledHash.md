---
name: SetScenarioGroupEnabledHash
kind: native
category: TASK
status: stable
confidence: probable
---

# SetScenarioGroupEnabledHash

Enables or disables a scenario group by name or hash.

```lua
SetScenarioGroupEnabledHash(groupHash: Hash, enabled: boolean): void
```

## Parameters

- `groupHash` (Hash): Name or hash of the desired group.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(groupHash)
    SetScenarioGroupEnabledHash(groupHash, true)
end
```

See also: IsScenarioPointActive, DoesScenarioGroupExistHash
