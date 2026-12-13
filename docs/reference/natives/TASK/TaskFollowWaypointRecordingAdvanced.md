---
name: TaskFollowWaypointRecordingAdvanced
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskFollowWaypointRecordingAdvanced

Assigns waypoint playback with an extended settings record.

```lua
TaskFollowWaypointRecordingAdvanced(ped: Ped, recordingData: bytes[96]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `recordingData` (bytes[96]): Inline 96-byte record. Field meanings and initialisation requirements are only partly known.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use. The extended recording settings occupy 96 inline bytes.

## Example

```lua
-- TaskFollowWaypointRecordingAdvanced requires a verified, initialised record.
```
