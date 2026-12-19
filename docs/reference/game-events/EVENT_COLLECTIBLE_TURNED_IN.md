---
name: EVENT_COLLECTIBLE_TURNED_IN
kind: game-event
status: experimental
confidence: strong
---

# EVENT_COLLECTIBLE_TURNED_IN

Event classified as collectible turned in.

```lua
AddEventHandler('EVENT_COLLECTIBLE_TURNED_IN', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
