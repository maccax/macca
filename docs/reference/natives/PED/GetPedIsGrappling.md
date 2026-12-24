---
name: GetPedIsGrappling
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedIsGrappling

Checks whether this ped is grappling another character.

```lua
GetPedIsGrappling(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if this ped is grappling another character, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetPedIsGrappling(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
