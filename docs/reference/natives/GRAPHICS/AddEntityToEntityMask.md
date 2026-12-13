---
name: AddEntityToEntityMask
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AddEntityToEntityMask

Adds an entity to a rendering mask at full intensity.

```lua
AddEntityToEntityMask(entity: Entity, maskMode: integer): void
```

## Parameters

- `entity` (Entity): Current world entity handle.
- `maskMode` (integer): Entity-mask channel or mode. The meanings of the individual codes remain unconfirmed. Observed value 4.

## Returns

No return value.

## Notes

Client only.

See also: DisableEntitymask, RemoveEntityFromEntityMask, EnableEntitymask, AddEntityToEntityMaskWithIntensity
