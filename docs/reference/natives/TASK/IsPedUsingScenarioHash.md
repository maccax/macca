---
name: IsPedUsingScenarioHash
kind: native
category: TASK
status: stable
confidence: probable
---

# IsPedUsingScenarioHash

Checks whether the entity is using the named scenario type.

```lua
IsPedUsingScenarioHash(entity: Entity, scenarioType: Hash): boolean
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
    return IsPedUsingScenarioHash(entity, scenarioType)
end
```

See also: GetScenarioPointType, GetScenarioPointTypePedIsUsing
