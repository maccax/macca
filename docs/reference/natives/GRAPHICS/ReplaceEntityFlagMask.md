---
name: ReplaceEntityFlagMask
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# ReplaceEntityFlagMask

Replaces the entity flag mask with the supplied low 60 bits.

```lua
ReplaceEntityFlagMask(entity: Entity, mask: int64): void
```

## Parameters

- `entity` (Entity): Valid world entity.
- `mask` (int64): Complete mask with 60 usable bits.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReplaceEntityFlagMask(PlayerPedId(), 0)
```
