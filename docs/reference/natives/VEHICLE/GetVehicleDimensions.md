---
name: GetVehicleDimensions
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleDimensions

Gives the size of a vehicle: its two opposite corners in its own axes, x to the right, y to the front, z up.

```lua
GetVehicleDimensions(vehicle: Vehicle): (vector3, vector3)
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

- `minimum` (vector3): The rear left bottom corner, from the centre of the vehicle.
- `maximum` (vector3): The front right top corner, from the centre of the vehicle.

## Notes

Client only. Checked in game on 22/12/2026: the two corners of the car in its own axes: 1.94 m wide, 4.09 m long, 1.57 m high for an Akane.

## Example

```lua
local low, high = GetVehicleDimensions(GetVehiclePedIsUsing(PlayerPedId()))
print(('%.2f m long, %.2f m wide'):format(high.y - low.y, high.x - low.x))
```

See also: GetModelDimensions, GetEntityWorldPositionOfDimensions
