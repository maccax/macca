---
name: DoesEntityMatchFlagMask
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# DoesEntityMatchFlagMask

Tests whether the entity has every requested bit among the low 60 bits of the mask. An invalid entity gives false.

```lua
DoesEntityMatchFlagMask(entity: Entity, mask: int64): boolean
```

## Parameters

- `entity` (Entity): Handle of the target entity.
- `mask` (int64): Bit mask used to select the requested flags.

## Returns

Boolean. Tests whether the entity has every requested bit among the low 60 bits of the mask.

## Notes

Experimental client call.

See also: GetEntityMaxHealth, GetEntityModel
