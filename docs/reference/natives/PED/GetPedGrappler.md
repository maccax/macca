---
name: GetPedGrappler
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedGrappler

Returns the other ped in the grapple, whether this ped is holding or being held, or zero outside supported states.

```lua
GetPedGrappler(ped: Ped): Ped
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the grappling ped, or 0 if the ped is not held.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetPedGrappler(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
