---
name: GetScenarioPointTypePedIsUsing
kind: native
category: TASK
status: stable
confidence: probable
---

# GetScenarioPointTypePedIsUsing

Returns the scenario type code associated with the entity.

```lua
GetScenarioPointTypePedIsUsing(entity: Entity): integer
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The scenario type code associated with the entity.

## Notes

Client only.

## Example

```lua
print(GetScenarioPointTypePedIsUsing(PlayerPedId()))
```

See also: IsPedUsingScenarioHash, DeactivateScenarioPointsInVolume
