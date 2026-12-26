---
name: SetTrackedPointInfo
kind: native
category: GRAPHICS
status: stable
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
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance. Seen in the game: 5, 7.5, 10.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local point = CreateTrackedPoint()
SetTrackedPointInfo(point, GetEntityCoords(PlayerPedId()), 5.0)
Wait(500)
print(IsTrackedPointVisible(point))
DestroyTrackedPoint(point)
```

See also: DestroyTrackedPoint, CreateTrackedPoint, IsTrackedPointVisible, NumPixelsVisibleAtTrackedPoint
