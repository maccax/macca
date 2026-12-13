---
name: WaypointRecordingGetCoord
kind: native
category: TASK
status: experimental
confidence: guess
---

# WaypointRecordingGetCoord

Writes the coordinates of one recorded waypoint.

```lua
WaypointRecordingGetCoord(recordingId: integer, pointIndex: integer, coordsOut: out<vector3>): boolean
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `pointIndex` (integer): Index of a point in the supplied recording.
- `coordsOut` (out<vector3>): Writable output for the waypoint coordinates.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. No Lua binding for this reference layout. Valid point indices start at 0 and are strictly below the recording's point count. The output remains untouched when the point cannot be read.

## Example

```lua
-- WaypointRecordingGetCoord requires a typed binding for reference arguments.
```
