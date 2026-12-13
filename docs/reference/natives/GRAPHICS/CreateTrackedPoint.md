---
name: CreateTrackedPoint
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# CreateTrackedPoint

Allocates a point for measuring visibility. Release it with DestroyTrackedPoint.

```lua
CreateTrackedPoint(): uint32
```

## Returns

Visibility tracking handle to update, query and release.

## Notes

Client only.

See also: DestroyTrackedPoint, IsTrackedPointVisible, SetTrackedPointInfo, NumPixelsVisibleAtTrackedPoint
