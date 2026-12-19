---
name: EVENT_CREATED_PLAYER_PING
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CREATED_PLAYER_PING

A player creates a shared ping.

```lua
AddEventHandler('EVENT_CREATED_PLAYER_PING', function(data) end)
```

## Data

- `pingCreator` (entity handle): Character associated with the ping.
- `pingTarget` (entity handle): Ping target if present.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
