---
name: GetVehicleWaypointProgress
kind: native
category: TASK
status: stable
confidence: strong
---

# GetVehicleWaypointProgress

Returns the vehicle's progress index during waypoint playback.

```lua
GetVehicleWaypointProgress(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The vehicle's progress index during waypoint playback.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleWaypointProgress(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: HasRouteInGpsSlot, GetPedWaypointProgress, GetActiveVehicleMissionType
