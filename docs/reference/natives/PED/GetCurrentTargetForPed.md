---
name: GetCurrentTargetForPed
kind: native
category: PED
status: stable
confidence: strong
---

# GetCurrentTargetForPed

Returns the current target entity of the ped.

```lua
GetCurrentTargetForPed(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the current combat target, or 0 if the ped has no target.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetCurrentTargetForPed(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
