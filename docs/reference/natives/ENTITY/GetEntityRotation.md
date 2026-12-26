---
name: GetEntityRotation
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityRotation

Returns the entity's Euler angles in degrees, in the requested order.

```lua
GetEntityRotation(entity: Entity, rotationOrder: integer = 2): vector3
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `rotationOrder` (integer): Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.

## Returns

The entity's Euler angles in degrees, in the requested order.

## Notes

Client and server. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. On the server: the rotation of an object of the server; of the others it knows the heading only, x and y are 0.

## Example

```lua
local angles = GetEntityRotation(PlayerPedId(), 2)
print(angles.z)
```

See also: SetEntityRotation, SetEntityHeading, SetVehicleOnGroundProperly
