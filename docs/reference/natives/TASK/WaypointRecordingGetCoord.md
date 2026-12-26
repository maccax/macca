---
name: WaypointRecordingGetCoord
kind: native
category: TASK
status: experimental
confidence: verified
---

# WaypointRecordingGetCoord

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Writes the coordinates of one recorded waypoint.

```lua
WaypointRecordingGetCoord(recordingId: integer, pointIndex: integer): (boolean, vector3)
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `pointIndex` (integer): Index of a point in the supplied recording.

## Returns

- `found` (boolean): True when the operation reports success, otherwise false.
- `coordsOut` (vector3): Recorded waypoint position.

## Notes

Client only. Valid point indices start at 0 and are strictly below the recording's point count. The output remains untouched when the point cannot be read.
