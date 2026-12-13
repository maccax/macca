---
name: GetVehicleDoorAngleRatio
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleDoorAngleRatio

Returns the fraction of the door opening, from 0 closed to 1 fully open.

```lua
GetVehicleDoorAngleRatio(vehicle: Vehicle, doorIndex: integer): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `doorIndex` (integer): Door fitted on this model. Index 0 is the front left door. Indices 0 to 5 are commonly used.

## Returns

The fraction of the door opening, from 0 closed to 1 fully open.

## Notes

Client only.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then print(GetVehicleDoorAngleRatio(car, 0)) end
```

See also: SetVehicleDoorOpen, SetVehicleDoorsLocked
