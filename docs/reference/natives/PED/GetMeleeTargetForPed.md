---
name: GetMeleeTargetForPed
kind: native
category: PED
status: stable
confidence: strong
---

# GetMeleeTargetForPed

Returns the ped targeted in melee.

```lua
GetMeleeTargetForPed(ped: Ped): Ped
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the ped targeted by the melee action, or 0 if there is no target.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetMeleeTargetForPed(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
