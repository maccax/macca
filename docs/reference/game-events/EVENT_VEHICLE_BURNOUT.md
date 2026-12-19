---
name: EVENT_VEHICLE_BURNOUT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_VEHICLE_BURNOUT

Event classified as vehicle burnout.

```lua
AddEventHandler('EVENT_VEHICLE_BURNOUT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
