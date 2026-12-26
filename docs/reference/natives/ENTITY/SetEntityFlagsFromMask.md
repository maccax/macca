---
name: SetEntityFlagsFromMask
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityFlagsFromMask

Iterates the low 60 bits of a mask and applies the switch to the selected indices of a dynamic entity.

```lua
SetEntityFlagsFromMask(entity: Entity, mask: int64, enabled: boolean): void
```

## Parameters

- `entity` (Entity): World entity reference.
- `mask` (int64): Bit mask supplied to the operation. Individual flag meanings are not known yet.
- `enabled` (boolean): Switch passed to the operation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityFlagsFromMask(PlayerPedId(), 0, true)
```
