---
name: IsVehicleDrivingToDestination
kind: native
category: TASK
status: stable
confidence: strong
---

# IsVehicleDrivingToDestination

Checks for a drive to destination task on the vehicle.

```lua
IsVehicleDrivingToDestination(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

True if the vehicle has a task to drive to a destination.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleDrivingToDestination(GetVehiclePedIsUsing(PlayerPedId())))
```
