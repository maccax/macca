---
name: EVENT_INJURED_DRIVER
kind: game-event
status: experimental
confidence: strong
---

# EVENT_INJURED_DRIVER

Event classified as injured driver.

```lua
AddEventHandler('EVENT_INJURED_DRIVER', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
