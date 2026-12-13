---
name: IsExplosionActiveInArea
kind: native
category: FIRE
status: experimental
confidence: strong
---

# IsExplosionActiveInArea

Checks for an active explosion whose centre lies in the box.

```lua
IsExplosionActiveInArea(filterType: integer, cornerA: vector3, cornerB: vector3): boolean
```

## Parameters

- `filterType` (integer): Explosion type to match. −1 matches all types. This query accepts 0 through 67 for a specific type and returns false outside −1 through 67.
- `cornerA` (vector3): First corner of an axis-aligned world box, in metres. The corners can be supplied in either order.
- `cornerB` (vector3): Opposite corner in world metres. The test includes the box faces.

## Returns

true when an active matching explosion is inside the box.

## Notes

Client only.

See also: IsExplosionInSphere, IsExplosionInArea, IsExplosionInVolume
