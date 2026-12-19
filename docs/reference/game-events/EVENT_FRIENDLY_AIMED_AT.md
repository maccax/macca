---
name: EVENT_FRIENDLY_AIMED_AT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_FRIENDLY_AIMED_AT

Event classified as friendly aimed at.

```lua
AddEventHandler('EVENT_FRIENDLY_AIMED_AT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
