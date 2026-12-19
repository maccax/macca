---
name: EVENT_LEADER_ENTERED_CAR_AS_DRIVER
kind: game-event
status: experimental
confidence: strong
---

# EVENT_LEADER_ENTERED_CAR_AS_DRIVER

Identifies the leader entering a car as its driver.

```lua
AddEventHandler('EVENT_LEADER_ENTERED_CAR_AS_DRIVER', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
