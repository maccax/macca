---
name: IsVehicleLinkedToEntity
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsVehicleLinkedToEntity

Checks whether the vehicle associated with the second reference is the supplied vehicle.

```lua
IsVehicleLinkedToEntity(vehicle: Vehicle, otherEntity: Entity): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `otherEntity` (Entity): Live entity reference. Its subtype is not confirmed yet.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleLinkedToEntity(GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId()))
```
