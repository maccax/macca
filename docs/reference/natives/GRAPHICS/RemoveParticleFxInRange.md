---
name: RemoveParticleFxInRange
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# RemoveParticleFxInRange

Removes particle effects within a sphere in world space.

```lua
RemoveParticleFxInRange(position: vector3, radius: number): void
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance. Observed value 10.

## Returns

No return value.

## Notes

Client only.

See also: RemoveDecalsInRange, RemoveDecal, RemoveDecalsFromObject
