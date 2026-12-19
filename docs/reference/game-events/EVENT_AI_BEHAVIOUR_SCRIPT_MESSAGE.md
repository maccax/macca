---
name: EVENT_AI_BEHAVIOUR_SCRIPT_MESSAGE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_AI_BEHAVIOUR_SCRIPT_MESSAGE

Event identifier in group 0. Its gameplay trigger is unresolved.

```lua
AddEventHandler('EVENT_AI_BEHAVIOUR_SCRIPT_MESSAGE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
