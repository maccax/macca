---
name: GetPlayerServerId
kind: function
category: NETWORK
status: stable
confidence: verified
---

# GetPlayerServerId

Maps a local player index to its server ID.

```lua
GetPlayerServerId(player: integer): integer
```

## Parameters

- `player` (integer): A player index, from GetActivePlayers(). -1 is you.

## Returns

Their number on the server, or 0 when they are not in your world.

## Notes

Client only.

## Example

```lua
print(GetPlayerServerId(PlayerId()))
```

See also: GetPlayerFromServerId, PlayerId
