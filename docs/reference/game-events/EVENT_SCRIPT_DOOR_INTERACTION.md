---
name: EVENT_SCRIPT_DOOR_INTERACTION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SCRIPT_DOOR_INTERACTION

Identifies a scripted interaction with a door.

```lua
AddEventHandler('EVENT_SCRIPT_DOOR_INTERACTION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
