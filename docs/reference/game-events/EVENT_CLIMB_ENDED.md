---
name: EVENT_CLIMB_ENDED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CLIMB_ENDED

A character stops climbing.

```lua
AddEventHandler('EVENT_CLIMB_ENDED', function(data) end)
```

## Data

- `climber` (entity handle): Character climbing.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
