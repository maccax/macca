---
name: DoesEntityMatchFlagMask
kind: native
category: ENTITY
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesEntityMatchFlagMask(PlayerPedId(), 0))
```

See also: GetEntityMaxHealth, GetEntityModel
