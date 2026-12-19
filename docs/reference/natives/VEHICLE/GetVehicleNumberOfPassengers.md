---
name: GetVehicleNumberOfPassengers
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleNumberOfPassengers

Returns the vehicle's current passenger count.

```lua
GetVehicleNumberOfPassengers(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The vehicle's current passenger count.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleNumberOfPassengers(GetVehiclePedIsUsing(PlayerPedId())))
```
