---
name: IsPointOnRoad
kind: native
category: PATH
status: experimental
confidence: strong
---

# IsPointOnRoad

Tests whether a world point is on the road network.

```lua
IsPointOnRoad(position: vector3): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

True if a world point is on the road network, otherwise false.

## Notes

Client only.
