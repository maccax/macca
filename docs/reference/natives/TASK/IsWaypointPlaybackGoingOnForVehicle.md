---
name: IsWaypointPlaybackGoingOnForVehicle
kind: native
category: TASK
status: stable
confidence: strong
---

# IsWaypointPlaybackGoingOnForVehicle

Checks whether the vehicle is following the specified waypoint recording.

```lua
IsWaypointPlaybackGoingOnForVehicle(vehicle: Vehicle, recordingId: integer): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.

## Returns

true if the vehicle is following the specified waypoint recording, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWaypointPlaybackGoingOnForVehicle(GetVehiclePedIsUsing(PlayerPedId()), 0))
```
