---
name: EVENT_INJURED_OWNER
kind: game-event
status: experimental
confidence: strong
---

# EVENT_INJURED_OWNER

Event classified as injured owner.

```lua
AddEventHandler('EVENT_INJURED_OWNER', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
