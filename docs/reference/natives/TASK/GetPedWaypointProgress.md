---
name: GetPedWaypointProgress
kind: native
category: TASK
status: stable
confidence: strong
---

# GetPedWaypointProgress

Returns the ped's waypoint progress index.

```lua
GetPedWaypointProgress(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The ped's waypoint progress index.

## Notes

Client only. The numbering of waypoints and the value outside an active route are not confirmed yet.

## Example

```lua
print(GetPedWaypointProgress(PlayerPedId()))
```

See also: GetVehicleWaypointProgress, HasRouteInGpsSlot, GetActiveVehicleMissionType
