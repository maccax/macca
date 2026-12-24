---
name: DestroyTrackedPoint
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local point = CreateTrackedPoint()
SetTrackedPointInfo(point, GetEntityCoords(PlayerPedId()), 5.0)
Wait(500)
print(IsTrackedPointVisible(point))
DestroyTrackedPoint(point)
```

See also: CreateTrackedPoint, IsTrackedPointVisible, SetTrackedPointInfo, NumPixelsVisibleAtTrackedPoint
