---
name: EVENT_DESTROYED_PLAYER_PING
kind: game-event
status: experimental
confidence: strong
---

# EVENT_DESTROYED_PLAYER_PING

A player ping is removed.

```lua
AddEventHandler('EVENT_DESTROYED_PLAYER_PING', function(data) end)
```

## Data

- `pingCreator` (entity handle): Character associated with the ping.
- `pingTarget` (entity handle): Ping target if present.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
