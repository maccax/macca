---
name: Unnamed_14071
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# Unnamed_14071

Applies a descriptor and two settings to a dynamic entity after checking the target component.

```lua
Unnamed_14071(entity: Entity, descriptor: input pointer, setting: integer, option: integer): void
```

## Parameters

- `entity` (Entity): Handle of the target entity.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 48 bytes from the base.
- `setting` (integer): Signed 32-bit integer in position 3. Its exact role is unresolved.
- `option` (integer): Signed 32-bit integer in position 4. Its exact role is unresolved.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

See also: SetEntityVelocity, SetEntityRotation

Nobody knows its real name yet: `Unnamed_14071` is a placeholder. An idea? Open an issue.
