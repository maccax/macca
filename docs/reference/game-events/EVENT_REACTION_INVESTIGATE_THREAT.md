---
name: EVENT_REACTION_INVESTIGATE_THREAT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_REACTION_INVESTIGATE_THREAT

Event classified as reaction investigate threat.

```lua
AddEventHandler('EVENT_REACTION_INVESTIGATE_THREAT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
