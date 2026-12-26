---
name: Unnamed_14001
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# Unnamed_14001

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Computes an unsigned result from a resolved entity, a code, a ped and an option. A missing primary entity gives zero.

```lua
Unnamed_14001(entity: Entity, code: integer, ped: Ped, option: boolean): uint32
```

## Parameters

- `entity` (Entity): Handle of the target entity.
- `code` (integer): Lookup code for the entity.
- `ped` (Ped): Handle of the target ped.
- `option` (boolean): Calculation option with an unknown effect.

## Returns

Unsigned integer. A missing primary entity gives zero.

## Notes

Experimental client call.

See also: GetEntitySpeed

Nobody knows its real name yet: `Unnamed_14001` is a placeholder. An idea? Open an issue.
