---
name: WaypointRecordingGetSpeedAtPoint
kind: native
category: TASK
status: experimental
confidence: strong
---

# WaypointRecordingGetSpeedAtPoint

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the speed recorded at a particular waypoint.

```lua
WaypointRecordingGetSpeedAtPoint(recordingId: integer, pointIndex: integer): number
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `pointIndex` (integer): Index of a point in the supplied recording. Seen in the game: 1.

## Returns

The speed recorded at a particular waypoint.

## Notes

Client only.
