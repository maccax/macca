---
name: GetIsWaypointRecordingLoaded
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetIsWaypointRecordingLoaded

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a waypoint recording has finished loading.

```lua
GetIsWaypointRecordingLoaded(recordingId: integer): boolean
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.

## Returns

true if a waypoint recording has finished loading, otherwise false.

## Notes

Client only.
