---
name: RemoveDecalsInRange
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# RemoveDecalsInRange

Removes surface decals within a sphere in world space.

```lua
RemoveDecalsInRange(position: vector3, radius: number): void
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance.

## Returns

No return value.

## Notes

Client only.

See also: RemoveParticleFxInRange, RemoveDecal, RemoveDecalsFromObject
