---
name: GetPlayerPed
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerPed

Looks up the ped controlled by the supplied player index.

> In a script, `GetPlayerPed(...)` is [the function of Macca](../../functions/GetPlayerPed.md). This page is the native of the game that has the same name.

```lua
GetPlayerPed(player: integer): Ped
```

## Parameters

- `player` (integer): Only the low byte is read. 0 and 255 (also -1) resolve the local player. Other byte values yield an empty handle in this version. Observed values include 0, 255.

## Returns

Player ped handle, or 0 when the player cannot be found.

## Notes

Client only. This name selects the game native. GetPlayerPed is also available as a layer function. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerPed(0))
```

See also: IsPedAPlayer
