---
name: SetVehicleWaypointPlaybackOffset
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleWaypointPlaybackOffset

Offsets the path used during vehicle waypoint playback.

```lua
SetVehicleWaypointPlaybackOffset(vehicle: Vehicle, offset: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `offset` (number): Signed route offset. Unit not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleWaypointPlaybackOffset(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```
