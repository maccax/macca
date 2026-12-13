---
name: IsPedEvasiveDiving
kind: native
category: PED
status: experimental
confidence: guess
---

# IsPedEvasiveDiving

Checks for an evasive dive and writes the entity being evaded.

```lua
IsPedEvasiveDiving(ped: Ped, outEntity: out<Entity>): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `outEntity` (out<Entity>): Writable storage for the resulting entity reference.

## Returns

true if an evasive dive and writes the entity being evaded is detected, otherwise false.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by IsPedEvasiveDiving.
```

See also: DoesEntityExist, IsEntityAPed
