---
name: VehicleWaypointPlaybackUseDefaultSpeed
kind: native
category: TASK
status: stable
confidence: strong
---

# VehicleWaypointPlaybackUseDefaultSpeed

Restores the recording's default playback speed for the vehicle.

```lua
VehicleWaypointPlaybackUseDefaultSpeed(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
VehicleWaypointPlaybackUseDefaultSpeed(GetVehiclePedIsUsing(PlayerPedId()))
```
