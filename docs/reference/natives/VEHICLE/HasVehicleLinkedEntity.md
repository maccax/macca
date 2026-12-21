---
name: HasVehicleLinkedEntity
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# HasVehicleLinkedEntity

Checks whether the vehicle has a link to another entity.

```lua
HasVehicleLinkedEntity(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Checks whether the vehicle has a link to another entity.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasVehicleLinkedEntity(GetVehiclePedIsUsing(PlayerPedId())))
```
