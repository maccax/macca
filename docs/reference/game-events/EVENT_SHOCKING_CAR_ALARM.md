---
name: EVENT_SHOCKING_CAR_ALARM
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOCKING_CAR_ALARM

Identifies a reaction stimulus involving a car alarm sounding.

```lua
AddEventHandler('EVENT_SHOCKING_CAR_ALARM', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
