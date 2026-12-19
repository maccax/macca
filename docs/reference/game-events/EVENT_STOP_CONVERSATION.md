---
name: EVENT_STOP_CONVERSATION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_STOP_CONVERSATION

Identifies the end of a conversation.

```lua
AddEventHandler('EVENT_STOP_CONVERSATION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
