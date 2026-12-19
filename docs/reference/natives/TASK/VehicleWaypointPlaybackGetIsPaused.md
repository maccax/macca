---
name: VehicleWaypointPlaybackGetIsPaused
kind: native
category: TASK
status: stable
confidence: strong
---

# VehicleWaypointPlaybackGetIsPaused

Checks whether vehicle waypoint playback is paused.

```lua
VehicleWaypointPlaybackGetIsPaused(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

true if vehicle waypoint playback is paused, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(VehicleWaypointPlaybackGetIsPaused(GetVehiclePedIsUsing(PlayerPedId())))
```
