---
name: NumPixelsVisibleAtTrackedPoint
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# NumPixelsVisibleAtTrackedPoint

Counts the visible pixels recorded for a tracked point.

```lua
NumPixelsVisibleAtTrackedPoint(point: integer): integer
```

## Parameters

- `point` (integer): Tracking handle returned by CreateTrackedPoint.

## Returns

Number of visible pixels for the tracked point.

## Notes

Client only.

See also: DestroyTrackedPoint, CreateTrackedPoint, IsTrackedPointVisible, SetTrackedPointInfo
