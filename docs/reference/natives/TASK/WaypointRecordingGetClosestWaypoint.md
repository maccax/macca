---
name: WaypointRecordingGetClosestWaypoint
kind: native
category: TASK
status: experimental
confidence: verified
---

# WaypointRecordingGetClosestWaypoint

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Writes the closest waypoint index within a recording's search interval.

```lua
WaypointRecordingGetClosestWaypoint(recordingId: integer, position: vector3, firstPoint: integer = 0, lastPoint: integer = -1): (boolean, integer)
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `position` (vector3): World position in x, y, z order.
- `firstPoint` (integer): Starting index, zero for the first point.
- `lastPoint` (integer): Upper bound, -1 to search to the end.

## Returns

- `found` (boolean): True when the operation reports success, otherwise false.
- `pointOut` (integer): Index of the nearest waypoint.

## Notes

Client only. The recording must be loaded. An upper bound of -1 requests an unrestricted search. A nonnegative output index indicates success.
