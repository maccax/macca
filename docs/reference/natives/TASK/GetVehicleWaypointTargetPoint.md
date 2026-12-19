---
name: GetVehicleWaypointTargetPoint
kind: native
category: TASK
status: stable
confidence: strong
---

# GetVehicleWaypointTargetPoint

Returns the vehicle's current target waypoint index.

```lua
GetVehicleWaypointTargetPoint(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The vehicle's current target waypoint index.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleWaypointTargetPoint(GetVehiclePedIsUsing(PlayerPedId())))
```
