---
name: WaypointRecordingGetNumPoints
kind: native
category: TASK
status: experimental
confidence: verified
---

# WaypointRecordingGetNumPoints

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Writes the number of points in the waypoint recording.

```lua
WaypointRecordingGetNumPoints(recordingId: integer): (boolean, integer)
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.

## Returns

- `found` (boolean): True when the operation reports success, otherwise false.
- `countOut` (integer): Point count, zero on failure.

## Notes

Client only. Read the count only after a successful lookup of a loaded recording.
