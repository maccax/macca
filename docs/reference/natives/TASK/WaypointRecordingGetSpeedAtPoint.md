---
name: WaypointRecordingGetSpeedAtPoint
kind: native
category: TASK
status: experimental
confidence: strong
---

# WaypointRecordingGetSpeedAtPoint

Returns the speed recorded at a particular waypoint.

```lua
WaypointRecordingGetSpeedAtPoint(recordingId: integer, pointIndex: integer): number
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `pointIndex` (integer): Index of a point in the supplied recording. Observed values include 1.

## Returns

The speed recorded at a particular waypoint.

## Notes

Client only.
