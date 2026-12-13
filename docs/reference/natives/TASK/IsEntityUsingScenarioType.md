---
name: IsEntityUsingScenarioType
kind: native
category: TASK
status: stable
confidence: probable
---

# IsEntityUsingScenarioType

Checks whether the entity is using the named scenario type.

```lua
IsEntityUsingScenarioType(entity: Entity, scenarioType: Hash): boolean
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `scenarioType` (Hash): Name or hash of the scenario type to match.

## Returns

true if the entity is using the named scenario type, otherwise false.

## Notes

Client only.

## Example

```lua
local function query(entity, scenarioType)
    return IsEntityUsingScenarioType(entity, scenarioType)
end
```

See also: GetScenarioPointType, GetEntityScenarioType
