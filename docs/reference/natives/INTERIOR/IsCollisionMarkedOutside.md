---
name: IsCollisionMarkedOutside
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# IsCollisionMarkedOutside

Checks whether the collision geometry at a world point is classified as outdoors.

```lua
IsCollisionMarkedOutside(position: vector3): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

True if the collision geometry at a world point is classified as outdoors, otherwise false.

## Notes

Client only.
