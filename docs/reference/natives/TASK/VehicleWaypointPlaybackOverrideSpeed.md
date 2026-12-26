---
name: VehicleWaypointPlaybackOverrideSpeed
kind: native
category: TASK
status: stable
confidence: strong
---

# VehicleWaypointPlaybackOverrideSpeed

Overrides the speed of vehicle waypoint playback.

```lua
VehicleWaypointPlaybackOverrideSpeed(vehicle: Vehicle, speed: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
VehicleWaypointPlaybackOverrideSpeed(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```
