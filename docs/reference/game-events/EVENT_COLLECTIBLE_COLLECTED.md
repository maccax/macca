---
name: EVENT_COLLECTIBLE_COLLECTED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_COLLECTIBLE_COLLECTED

Reports collection of a collectible item.

```lua
AddEventHandler('EVENT_COLLECTIBLE_COLLECTED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
