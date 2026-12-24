---
name: SetPedDesiresGroup
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedDesiresGroup

Changes the ped's preference for belonging to a group.

```lua
SetPedDesiresGroup(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetPedDesiresGroup(PlayerPedId(), true)
```

See also: DoesEntityExist, IsEntityAPed
