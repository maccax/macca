---
name: Unnamed_14001
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# Unnamed_14001

Computes an unsigned result from a resolved entity, a code, a ped and an option. A missing primary entity gives zero.

```lua
Unnamed_14001(entity: Entity, code: integer, ped: Ped, option: boolean): uint32
```

## Parameters

- `entity` (Entity): Handle of the target entity.
- `code` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved.
- `ped` (Ped): Handle of the target ped.
- `option` (boolean): Boolean in position 4. Its exact role is unresolved.

## Returns

Unsigned integer. A missing primary entity gives zero.

## Notes

Experimental client call.

See also: GetEntitySpeed

Nobody knows its real name yet: `Unnamed_14001` is a placeholder. An idea? Open an issue.
