---
name: EVENT_OBJECT_COLLISION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_OBJECT_COLLISION

Identifies a collision with an object.

```lua
AddEventHandler('EVENT_OBJECT_COLLISION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
