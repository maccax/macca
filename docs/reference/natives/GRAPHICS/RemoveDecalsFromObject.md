---
name: RemoveDecalsFromObject
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# RemoveDecalsFromObject

Removes surface decals attached to an object.

```lua
RemoveDecalsFromObject(object: Entity): void
```

## Parameters

- `object` (Entity): Live world object whose decals should be removed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- object: what CreateObject gave, or one found with GetEntitiesNearPoint.
RemoveDecalsFromObject(object)
```

See also: RemoveParticleFxInRange, RemoveDecalsInRange, RemoveDecal
