---
name: GetWaypointDistanceAlongRoute
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetWaypointDistanceAlongRoute

Returns the distance along the route at the selected waypoint.

```lua
GetWaypointDistanceAlongRoute(recordingId: integer, pointIndex: integer): number
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `pointIndex` (integer): Index of a point in the supplied recording.

## Returns

The distance along the route at the selected waypoint.

## Notes

Client only.
