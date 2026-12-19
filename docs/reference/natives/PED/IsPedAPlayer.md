---
name: IsPedAPlayer
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedAPlayer

Checks whether the ped is a player character.

```lua
IsPedAPlayer(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true for a player-controlled ped.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedAPlayer(PlayerPedId()))
```

See also: GetPlayerPed
