---
name: EVENT_TEXT_MESSAGE_RECEIVED
kind: game-event
status: experimental
confidence: probable
---

# EVENT_TEXT_MESSAGE_RECEIVED

Identifies receipt of a text message.

```lua
AddEventHandler('EVENT_TEXT_MESSAGE_RECEIVED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
