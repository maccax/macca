---
name: DeleteEntity
kind: native
category: ENTITY
status: stable
confidence: probable
---

# DeleteEntity

Removes the specified entity from the world.

```lua
DeleteEntity(entity: Entity): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

No return value.

## Notes

Client only. Removes a vehicle, a ped or an object, whoever created it, within a frame or two: recheck DoesEntityExist afterwards. Never your own ped.

## Example

```lua
local function removeCreatedEntity(entity)
    if DoesEntityExist(entity) then DeleteEntity(entity) end
end
```

See also: DoesEntityExist, IsEntityDead
