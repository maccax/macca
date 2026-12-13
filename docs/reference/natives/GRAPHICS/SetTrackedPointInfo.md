---
name: SetTrackedPointInfo
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetTrackedPointInfo

Sets the world position and radius of a visibility tracking point.

```lua
SetTrackedPointInfo(point: integer, position: vector3, radius: number): void
```

## Parameters

- `point` (integer): Tracking handle returned by CreateTrackedPoint.
- `position` (vector3): World position in metres, in x, y, z order.
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance. Observed values 5, 7.5, 10.

## Returns

No return value.

## Notes

Client only.

See also: DestroyTrackedPoint, CreateTrackedPoint, IsTrackedPointVisible, NumPixelsVisibleAtTrackedPoint
