---
name: GetVehicleWheelCount
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleWheelCount

Returns the number of registered wheels, or zero without a wheel component.

```lua
GetVehicleWheelCount(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

The registered wheel count, or 0 without a wheel component.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleWheelCount(GetVehiclePedIsUsing(PlayerPedId())))
```
