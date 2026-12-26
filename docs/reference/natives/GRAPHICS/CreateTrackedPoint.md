---
name: CreateTrackedPoint
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Macca releases what you got from it when your resource stops.

## Example

```lua
local point = CreateTrackedPoint()
SetTrackedPointInfo(point, GetEntityCoords(PlayerPedId()), 5.0)
Wait(500)
print(IsTrackedPointVisible(point))
DestroyTrackedPoint(point)
```

See also: DestroyTrackedPoint, IsTrackedPointVisible, SetTrackedPointInfo, NumPixelsVisibleAtTrackedPoint
