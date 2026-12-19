---
name: EVENT_SHORT_SWITCH_STATE_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHORT_SWITCH_STATE_CHANGED

A quick character switch reaches a new stage.

```lua
AddEventHandler('EVENT_SHORT_SWITCH_STATE_CHANGED', function(data) end)
```

## Data

- `state` (integer): State reached.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
