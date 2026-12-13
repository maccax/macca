---
name: GetActiveVehicleMissionType
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetActiveVehicleMissionType

Returns the mission type code for the vehicle’s current task.

```lua
GetActiveVehicleMissionType(vehicle: Vehicle): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

The mission type code for the vehicle’s current task.

## Notes

Client only. The meanings of all result codes have not been established.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then print(GetActiveVehicleMissionType(vehicle)) end
```

See also: GetPedWaypointProgress, GetVehicleWaypointProgress
