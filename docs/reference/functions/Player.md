---
name: Player
kind: function
category: PLAYER
status: stable
confidence: verified
---

# Player

Values attached to a player, that everyone can read.

```lua
Player(serverId: integer): {state: table}
```

## Parameters

- `serverId` (integer): The number of a player on the server.

## Returns

The player, with their state.

## Notes

Client and server. Each read gives a copy: write the whole table again to change it. On the server, writing reaches every player. On the client, state.key = value stays in your own game; state:set(key, value, true) reaches everyone, only for yourself and for the entities you simulate. The server can refuse every client write: set scripting_clientStateWrites 0. The state leaves with the player.

## Example

```lua
-- server
Player(source).state.job = 'police'
-- client or server
print(Player(3).state.job)
```

See also: Entity, AddStateBagChangeHandler, GetPlayerServerId
