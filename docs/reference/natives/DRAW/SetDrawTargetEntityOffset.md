---
name: SetDrawTargetEntityOffset
kind: native
category: DRAW
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetDrawTargetEntityOffset(0, PlayerPedId(), 1.0, true)
```
