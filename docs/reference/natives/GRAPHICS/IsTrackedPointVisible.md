---
name: IsTrackedPointVisible
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# IsTrackedPointVisible

Checks whether a tracked point has been recorded as visible.

```lua
IsTrackedPointVisible(point: integer): boolean
```

## Parameters

- `point` (integer): Tracking handle returned by CreateTrackedPoint.

## Returns

True when more than ten pixels are visible for this point.

## Notes

Visibility requires more than ten visible pixels.

See also: DestroyTrackedPoint, CreateTrackedPoint, SetTrackedPointInfo, NumPixelsVisibleAtTrackedPoint
