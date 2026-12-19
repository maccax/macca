---
name: RemoveDecal
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# RemoveDecal

Removes one decal by its handle.

```lua
RemoveDecal(decal: integer): void
```

## Parameters

- `decal` (integer): Handle for the surface decal to remove.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveDecal(0)
```

See also: RemoveParticleFxInRange, RemoveDecalsInRange, RemoveDecalsFromObject
