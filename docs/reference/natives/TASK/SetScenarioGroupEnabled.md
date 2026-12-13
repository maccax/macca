---
name: SetScenarioGroupEnabled
kind: native
category: TASK
status: stable
confidence: probable
---

# SetScenarioGroupEnabled

Enables or disables a scenario group by name or hash.

```lua
SetScenarioGroupEnabled(groupHash: Hash, enabled: boolean): void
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
    SetScenarioGroupEnabled(groupHash, true)
end
```

See also: IsScenarioPointEligible, DoesScenarioGroupExist
