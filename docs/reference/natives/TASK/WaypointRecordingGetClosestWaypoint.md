---
name: WaypointRecordingGetClosestWaypoint
kind: native
category: TASK
status: experimental
confidence: guess
---

# WaypointRecordingGetClosestWaypoint

Writes the closest waypoint index within a recording’s search interval.

```lua
WaypointRecordingGetClosestWaypoint(recordingId: integer, position: vector3, pointOut: out<integer>, firstPoint: integer, lastPoint: integer): boolean
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `position` (vector3): World position in x, y, z order.
- `pointOut` (out<integer>): Writable output for the matching waypoint index.
- `firstPoint` (integer): Lower waypoint index for the search. Observed values include 0.
- `lastPoint` (integer): Upper waypoint index for the search. Observed values include -1.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. No Lua binding for this reference layout. The recording must be loaded. An upper bound of −1 requests an unrestricted search. A nonnegative output index indicates success.

## Example

```lua
-- WaypointRecordingGetClosestWaypoint requires a typed binding for reference arguments.
```
