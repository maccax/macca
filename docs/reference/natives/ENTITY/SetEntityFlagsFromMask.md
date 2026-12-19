---
name: SetEntityFlagsFromMask
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityFlagsFromMask

Iterates the low 60 bits of a mask and applies the switch to the selected indices of a dynamic entity.

```lua
SetEntityFlagsFromMask(entity: Entity, mask: int64, enabled: boolean): void
```

## Parameters

- `entity` (Entity): World entity reference.
- `mask` (int64): Bit mask supplied to the operation. Individual flag meanings are unresolved.
- `enabled` (boolean): Switch passed to the operation.

## Returns

No return value.

## Notes

Experimental client call.
