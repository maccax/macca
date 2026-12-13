---
name: GetVehicleDoorLockStatus
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleDoorLockStatus

Returns the door lock state code for the vehicle.

```lua
GetVehicleDoorLockStatus(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

The door lock state code for the vehicle.

## Notes

Client only.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then print(GetVehicleDoorLockStatus(car)) end
```

See also: SetVehicleDoorsLocked, SetVehicleDoorsShut
