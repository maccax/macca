---
name: EVENT_PLAYER_RELATIONSHIP_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PLAYER_RELATIONSHIP_CHANGED

Identifies a player relationship changing.

```lua
AddEventHandler('EVENT_PLAYER_RELATIONSHIP_CHANGED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
