---
name: GetPlayerPed
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerPed

Looks up the local character by player index.

```lua
GetPlayerPed(player: integer): Ped
```

## Parameters

- `player` (integer): A player index, from GetActivePlayers(). -1 is you.

## Returns

The ped of that player, or 0 when they are not in your world.

## Notes

Client and server. On the client: -1 is this player. On the server: the number of the player's character, from playerJoining on; 0 for a player who is not there.

## Example

```lua
local ped = GetPlayerPed(-1)
if ped ~= 0 then print(GetEntityHealth(ped)) end
```

See also: PlayerPedId, PlayerId
