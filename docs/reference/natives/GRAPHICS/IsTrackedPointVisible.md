---
name: IsTrackedPointVisible
kind: native
category: GRAPHICS
status: stable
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

Client only. Visibility requires more than ten visible pixels. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local point = CreateTrackedPoint()
SetTrackedPointInfo(point, GetEntityCoords(PlayerPedId()), 5.0)
Wait(500)
print(IsTrackedPointVisible(point))
DestroyTrackedPoint(point)
```

See also: DestroyTrackedPoint, CreateTrackedPoint, SetTrackedPointInfo, NumPixelsVisibleAtTrackedPoint
