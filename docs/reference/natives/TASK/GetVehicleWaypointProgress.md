---
name: GetVehicleWaypointProgress
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetVehicleWaypointProgress

Returns the vehicle’s progress index during waypoint playback.

```lua
GetVehicleWaypointProgress(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The vehicle’s progress index during waypoint playback.

## Notes

Client only.

See also: HasRouteInGpsSlot, GetPedWaypointProgress, GetActiveVehicleMissionType
