---
name: SetDrawTargetEntityOffset
kind: native
category: DRAW
status: experimental
confidence: strong
---

# SetDrawTargetEntityOffset

Clamps an input scalar to -100 through 100 for an entity on a render target. The flag selects replacement or addition to the previous value. The stored value is clamped again to -100 through 0.

```lua
SetDrawTargetEntityOffset(targetIndex: integer, entity: Entity, offset: number, replace: boolean): void
```

## Parameters

- `targetIndex` (integer): Render target slot, 0 through 7. The sentinel -1 resolves to the empty identifier.
- `entity` (Entity): Handle of the target entity.
- `offset` (number): Offset for this entity, the total stays between minus one hundred and zero.
- `replace` (boolean): True replaces the stored value. False adds to it.

## Returns

No return value.

## Notes

Experimental client call.
