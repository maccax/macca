---
name: VehicleWaypointPlaybackOverrideSpeed
kind: native
category: TASK
status: experimental
confidence: strong
---

# VehicleWaypointPlaybackOverrideSpeed

Overrides the speed of vehicle waypoint playback.

```lua
VehicleWaypointPlaybackOverrideSpeed(vehicle: Vehicle, speed: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.

## Returns

No return value.

## Notes

Client only.
