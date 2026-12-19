---
name: IsVehicleOnAllWheels
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleOnAllWheels

Checks whether the vehicle is on all its wheels.

```lua
IsVehicleOnAllWheels(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

true if the vehicle is on all its wheels, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleOnAllWheels(GetVehiclePedIsUsing(PlayerPedId())))
```
