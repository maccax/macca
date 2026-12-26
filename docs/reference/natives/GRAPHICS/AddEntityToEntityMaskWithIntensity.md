---
name: AddEntityToEntityMaskWithIntensity
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AddEntityToEntityMaskWithIntensity

Adds an entity to a rendering mask with a chosen intensity.

```lua
AddEntityToEntityMaskWithIntensity(entity: Entity, maskMode: integer, intensity: number): void
```

## Parameters

- `entity` (Entity): Current world entity handle.
- `maskMode` (integer): Entity-mask channel or mode. The meanings of the individual codes are not confirmed yet. Seen in the game: 5.
- `intensity` (number): Brightness or contribution multiplier for the selected effect. An upper limit is not confirmed yet. Seen in the game: 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddEntityToEntityMaskWithIntensity(PlayerPedId(), 5, 1.0)
```

See also: DisableEntitymask, RemoveEntityFromEntityMask, EnableEntitymask, AddEntityToEntityMask
