---
name: RemoveDecalsInRange
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveDecalsInRange(GetEntityCoords(PlayerPedId()), 1.0)
```

See also: RemoveParticleFxInRange, RemoveDecal, RemoveDecalsFromObject
