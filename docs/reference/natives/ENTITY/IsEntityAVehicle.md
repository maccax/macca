---
name: IsEntityAVehicle
kind: native
category: ENTITY
status: stable
confidence: verified
---

# IsEntityAVehicle

Checks whether the entity is a vehicle.

```lua
IsEntityAVehicle(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

true if the entity is a vehicle, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsEntityAVehicle(PlayerPedId()))
```

See also: IsEntityAnObject, GetEntityType
