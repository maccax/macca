---
name: UseWaypointRecordingAsAssistedMovementRoute
kind: native
category: TASK
status: experimental
confidence: strong
---

# UseWaypointRecordingAsAssistedMovementRoute

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Uses a waypoint recording as an assisted movement route.

```lua
UseWaypointRecordingAsAssistedMovementRoute(recordingId: integer, enabled: boolean, startDistance: number, endDistance: number, modeSwitch: boolean, routeOption: boolean, optionA: boolean): void
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.
- `startDistance` (number): Distance setting for the beginning of the assisted route.
- `endDistance` (number): Distance setting for the end of the assisted route.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `routeOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
