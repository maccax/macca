---
name: IsPedInWrithe
kind: native
category: TASK
status: stable
confidence: strong
---

# IsPedInWrithe

Checks whether the ped is in a wounded writhing state.

```lua
IsPedInWrithe(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is in a wounded writhing state, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(IsPedInWrithe(PlayerPedId()))
```

See also: IsPedFatallyInjured, IsPedGettingUp
