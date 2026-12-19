---
name: EVENT_AI_BEHAVIOUR_STARTED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_AI_BEHAVIOUR_STARTED

Reports the start of an AI behaviour.

```lua
AddEventHandler('EVENT_AI_BEHAVIOUR_STARTED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
