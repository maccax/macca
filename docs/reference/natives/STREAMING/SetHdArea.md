---
name: SetHdArea
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# SetHdArea

Specifies a region to receive high-detail streaming.

```lua
SetHdArea(center: vector3, radius: number): void
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center. Observed examples include 0.5.

## Returns

No direct return value.

## Notes

Client only.
