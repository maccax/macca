---
name: EVENT_LOCKED_DOOR
kind: game-event
status: experimental
confidence: probable
---

# EVENT_LOCKED_DOOR

Event classified as locked door.

```lua
AddEventHandler('EVENT_LOCKED_DOOR', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
