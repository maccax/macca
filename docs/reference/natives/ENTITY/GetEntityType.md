---
name: GetEntityType
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityType

Returns the entity class code, with 0 when it does not exist or is of another kind, 1 for a ped and 2 for a vehicle.

```lua
GetEntityType(entity: Entity): uint32
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The entity class code, with 0 when it does not exist or is of another kind, 1 for a ped and 2 for a vehicle.

## Notes

Client and server. Code 3 is associated with an object. Use the class predicates when testing a specific class.

## Example

```lua
print(GetEntityType(PlayerPedId()))
```

See also: IsEntityAVehicle, IsEntityAPed, GetEntityModel
