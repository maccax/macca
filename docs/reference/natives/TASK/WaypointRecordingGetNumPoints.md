---
name: WaypointRecordingGetNumPoints
kind: native
category: TASK
status: experimental
confidence: guess
---

# WaypointRecordingGetNumPoints

Writes the number of points in the waypoint recording.

```lua
WaypointRecordingGetNumPoints(recordingId: integer, countOut: out<integer>): boolean
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `countOut` (out<integer>): Writable integer output for the point count.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. No Lua binding for this reference layout. Read the count only after a successful lookup of a loaded recording.

## Example

```lua
-- WaypointRecordingGetNumPoints requires a typed binding for reference arguments.
```
