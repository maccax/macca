---
name: IsPedEvasiveDiving
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedEvasiveDiving

Checks for an evasive dive and writes the entity being evaded.

```lua
IsPedEvasiveDiving(ped: Ped): (boolean, Entity)
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

- `active` (boolean): True if an evasive dive and writes the entity being evaded is detected, otherwise false.
- `outEntity` (Entity): Entity being avoided if known, otherwise zero.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local active, outEntity = IsPedEvasiveDiving(PlayerPedId())
print(active, outEntity)
```

See also: DoesEntityExist, IsEntityAPed
