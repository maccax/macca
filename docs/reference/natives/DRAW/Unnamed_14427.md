---
name: Unnamed_14427
kind: native
category: DRAW
status: experimental
confidence: probable
---

# Unnamed_14427

Clamps an input scalar to -100 through 100 for an entity on a render target. The flag selects replacement or addition to the previous value. The stored value is clamped again to -100 through 0.

```lua
Unnamed_14427(targetIndex: integer, entity: Entity, value: number, replace: boolean): void
```

## Parameters

- `targetIndex` (integer): Render target slot, 0 through 7. The sentinel -1 resolves to the empty identifier.
- `entity` (Entity): Handle of the target entity.
- `value` (number): Single-precision number in position 3. Its exact role is unresolved. Unit unconfirmed. Observed values (-100).
- `replace` (boolean): True replaces the stored value. False adds to it. Observed values (1).

## Returns

No return value.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14427` is a placeholder. An idea? Open an issue.
