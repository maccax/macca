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

- `player` (integer): On the client, a player index, from GetActivePlayers(), or -1 for you. On the server, the number of the player: source, or one of GetPlayers().

## Returns

The ped of that player, or 0 when they are not there.

## Notes

Client and server. On the client: -1 is this player, and it is also what GetPlayerFromServerId gives for a player who is not in your world: test it first. On the server: the number of the player's character, from playerJoining on; 0 for a player who is not there.

## Example

```lua
local ped = GetPlayerPed(-1)
if ped ~= 0 then print(GetEntityHealth(ped)) end
```

See also: PlayerPedId, PlayerId
