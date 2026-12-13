---
name: GetEntityScenarioType
kind: native
category: TASK
status: stable
confidence: probable
---

# GetEntityScenarioType

Returns the scenario type code associated with the entity.

```lua
GetEntityScenarioType(entity: Entity): integer
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The scenario type code associated with the entity.

## Notes

Client only.

## Example

```lua
print(GetEntityScenarioType(PlayerPedId()))
```

See also: IsEntityUsingScenarioType, DeactivateScenarioPointsInVolume
