---
name: AddEntityToEntityMaskWithIntensity
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AddEntityToEntityMaskWithIntensity

Adds an entity to a rendering mask with a chosen intensity.

```lua
AddEntityToEntityMaskWithIntensity(entity: Entity, maskMode: integer, intensity: number): void
```

## Parameters

- `entity` (Entity): Current world entity handle.
- `maskMode` (integer): Entity-mask channel or mode. The meanings of the individual codes remain unconfirmed. Observed value 5.
- `intensity` (number): Brightness or contribution multiplier for the selected effect. An upper limit is unconfirmed. Observed value 1.

## Returns

No return value.

## Notes

Client only.

See also: DisableEntitymask, RemoveEntityFromEntityMask, EnableEntitymask, AddEntityToEntityMask
