---
name: RemoveEntityFromEntityMask
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# RemoveEntityFromEntityMask

Removes an entity from the rendering mask.

```lua
RemoveEntityFromEntityMask(entity: Entity): void
```

## Parameters

- `entity` (Entity): Current world entity handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveEntityFromEntityMask(PlayerPedId())
```

See also: DisableEntitymask, EnableEntitymask, AddEntityToEntityMask, AddEntityToEntityMaskWithIntensity
