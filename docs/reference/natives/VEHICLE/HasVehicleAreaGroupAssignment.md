---
name: HasVehicleAreaGroupAssignment
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# HasVehicleAreaGroupAssignment

Checks whether the vehicle has an assigned area group number. The group may no longer exist.

```lua
HasVehicleAreaGroupAssignment(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle in the world.

## Returns

True if the vehicle has an assigned area group number, even if the group no longer exists.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasVehicleAreaGroupAssignment(GetVehiclePedIsUsing(PlayerPedId())))
```
