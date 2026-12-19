---
name: GetVehicleEstimatedMaxSpeed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleEstimatedMaxSpeed

Returns the estimated maximum speed of the vehicle.

```lua
GetVehicleEstimatedMaxSpeed(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The estimated maximum speed of the vehicle.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleEstimatedMaxSpeed(GetVehiclePedIsUsing(PlayerPedId())))
```
