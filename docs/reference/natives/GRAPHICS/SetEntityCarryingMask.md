---
name: SetEntityCarryingMask
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetEntityCarryingMask

Replaces the entity's carrying flags with the low 61 bits of the mask.

```lua
SetEntityCarryingMask(entity: Entity, carryMask: int64): void
```

## Parameters

- `entity` (Entity): Valid world entity.
- `carryMask` (int64): Complete carrying mask with 61 usable bits.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityCarryingMask(PlayerPedId(), 0)
```
