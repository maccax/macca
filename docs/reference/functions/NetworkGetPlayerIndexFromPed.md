---
name: NetworkGetPlayerIndexFromPed
kind: function
category: PLAYER
status: stable
confidence: verified
---

# NetworkGetPlayerIndexFromPed

Finds which player a character belongs to.

```lua
NetworkGetPlayerIndexFromPed(ped: Ped): integer
```

## Parameters

- `ped` (Ped): The character.

## Returns

The index of the player, or -1 when it is nobody's character.

## Notes

Client only.

## Example

```lua
local player = NetworkGetPlayerIndexFromPed(ped)
if player ~= -1 then print(GetPlayerName(player)) end
```

See also: GetActivePlayers, GetPlayerPed
