---
name: AddEntityToEntityMask
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AddEntityToEntityMask

Adds an entity to a rendering mask at full intensity.

```lua
AddEntityToEntityMask(entity: Entity, maskMode: integer): void
```

## Parameters

- `entity` (Entity): Current world entity handle.
- `maskMode` (integer): Entity-mask channel or mode. The meanings of the individual codes are not confirmed yet. Seen in the game: 4.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddEntityToEntityMask(PlayerPedId(), 4)
```

See also: DisableEntitymask, RemoveEntityFromEntityMask, EnableEntitymask, AddEntityToEntityMaskWithIntensity
