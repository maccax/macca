---
name: IsVehicleDrivingToDestination
kind: native
category: TASK
status: experimental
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

Checks for a drive to destination task on the vehicle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsVehicleDrivingToDestination(GetVehiclePedIsUsing(PlayerPedId())))
```
