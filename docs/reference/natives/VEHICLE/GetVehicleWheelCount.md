---
name: GetVehicleWheelCount
kind: native
category: VEHICLE
status: experimental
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

Returns the number of registered wheels, or zero without a wheel component.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetVehicleWheelCount(GetVehiclePedIsUsing(PlayerPedId())))
```
