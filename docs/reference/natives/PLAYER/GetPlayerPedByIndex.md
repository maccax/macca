---
name: GetPlayerPedByIndex
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetPlayerPedByIndex

Looks up the ped controlled by the supplied player index.

```lua
GetPlayerPedByIndex(player: integer): Ped
```

## Parameters

- `player` (integer): Only the low byte is read. 0 and 255 (also −1) resolve the local player. Other byte values yield an empty handle in this version. Observed values include 0, 255.

## Returns

Player ped handle, or 0 when the player cannot be found.

## Notes

This name selects the game native. GetPlayerPed is also available as a layer function.

See also: IsPedAPlayer
