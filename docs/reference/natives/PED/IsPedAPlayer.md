---
name: IsPedAPlayer
kind: native
category: PED
status: experimental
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

Client only.

See also: GetPlayerPedByIndex
