---
name: RemoveParticleFxInRange
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# RemoveParticleFxInRange

Removes particle effects within a sphere in world space.

```lua
RemoveParticleFxInRange(position: vector3, radius: number): void
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance. Seen in the game: 10.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveParticleFxInRange(GetEntityCoords(PlayerPedId()), 10.0)
```

See also: RemoveDecalsInRange, RemoveDecal, RemoveDecalsFromObject
