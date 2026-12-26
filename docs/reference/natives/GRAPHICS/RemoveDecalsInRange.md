---
name: RemoveDecalsInRange
kind: native
category: GRAPHICS
status: stable
confidence: verified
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

Client only. Tried in game on 26/12/2026: within the radius, the marks on the ground go away, and so do the solid pieces that a crash leaves behind.

## Example

```lua
RemoveDecalsInRange(GetEntityCoords(PlayerPedId()), 1.0)
```

See also: RemoveParticleFxInRange, RemoveDecal, RemoveDecalsFromObject
