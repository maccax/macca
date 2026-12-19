---
name: EVENT_DISTURBANCE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_DISTURBANCE

Event classified as disturbance.

```lua
AddEventHandler('EVENT_DISTURBANCE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
