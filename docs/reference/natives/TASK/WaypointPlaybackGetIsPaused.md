---
name: WaypointPlaybackGetIsPaused
kind: native
category: TASK
status: experimental
confidence: strong
---

# WaypointPlaybackGetIsPaused

Checks whether the ped’s waypoint playback is paused.

```lua
WaypointPlaybackGetIsPaused(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped’s waypoint playback is paused, otherwise false.

## Notes

Client only.
