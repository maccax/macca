---
name: EVENT_INTERACTION_TRANSITION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_INTERACTION_TRANSITION

Event classified as interaction transition.

```lua
AddEventHandler('EVENT_INTERACTION_TRANSITION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
