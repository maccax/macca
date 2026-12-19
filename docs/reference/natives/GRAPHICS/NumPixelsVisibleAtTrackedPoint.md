---
name: NumPixelsVisibleAtTrackedPoint
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(NumPixelsVisibleAtTrackedPoint(0))
```

See also: DestroyTrackedPoint, CreateTrackedPoint, IsTrackedPointVisible, SetTrackedPointInfo
