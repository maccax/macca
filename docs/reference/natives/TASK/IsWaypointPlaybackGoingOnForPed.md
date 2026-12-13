---
name: IsWaypointPlaybackGoingOnForPed
kind: native
category: TASK
status: experimental
confidence: probable
---

# IsWaypointPlaybackGoingOnForPed

Checks whether the ped is following a particular waypoint recording.

```lua
IsWaypointPlaybackGoingOnForPed(ped: Ped, recordingId: integer): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.

## Returns

true if the ped is following a particular waypoint recording, otherwise false.

## Notes

Client only.
