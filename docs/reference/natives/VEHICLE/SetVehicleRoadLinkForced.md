---
name: SetVehicleRoadLinkForced
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetVehicleRoadLinkForced

Forces a road link for the vehicle using two positions.

```lua
SetVehicleRoadLinkForced(vehicle: Vehicle, startPosition: vector3, endPosition: vector3): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `startPosition` (vector3): World position at the start of the segment.
- `endPosition` (vector3): World position at the end of the segment.

## Returns

No return value.

## Notes

Client only.
