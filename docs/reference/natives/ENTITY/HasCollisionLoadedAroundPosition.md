---
name: HasCollisionLoadedAroundPosition
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# HasCollisionLoadedAroundPosition

Tests whether world collision data is loaded around the supplied point.

```lua
HasCollisionLoadedAroundPosition(position: vector3): boolean
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.

## Returns

True if world collision data is loaded around the supplied point.

## Notes

Client only.
