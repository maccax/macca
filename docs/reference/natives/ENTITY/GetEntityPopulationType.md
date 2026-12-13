---
name: GetEntityPopulationType
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityPopulationType

Returns the population classification code for the entity.

```lua
GetEntityPopulationType(entity: Entity): uint32
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The population classification code for the entity.

## Notes

Client only. Code 8 is distinguished. A complete list of population classes is unavailable.

See also: IsEntityAMissionEntity
