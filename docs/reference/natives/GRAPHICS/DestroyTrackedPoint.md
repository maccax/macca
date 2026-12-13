---
name: DestroyTrackedPoint
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# DestroyTrackedPoint

Releases a visibility tracking point allocated by the script.

```lua
DestroyTrackedPoint(point: integer): void
```

## Parameters

- `point` (integer): Tracking handle returned by CreateTrackedPoint.

## Returns

No return value.

## Notes

Client only.

See also: CreateTrackedPoint, IsTrackedPointVisible, SetTrackedPointInfo, NumPixelsVisibleAtTrackedPoint
