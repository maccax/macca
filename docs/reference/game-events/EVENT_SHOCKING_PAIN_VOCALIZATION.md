---
name: EVENT_SHOCKING_PAIN_VOCALIZATION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOCKING_PAIN_VOCALIZATION

Identifies a reaction stimulus involving a cry of pain.

```lua
AddEventHandler('EVENT_SHOCKING_PAIN_VOCALIZATION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
