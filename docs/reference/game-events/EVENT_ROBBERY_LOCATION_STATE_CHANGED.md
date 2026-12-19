---
name: EVENT_ROBBERY_LOCATION_STATE_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ROBBERY_LOCATION_STATE_CHANGED

A robbery location changes state.

```lua
AddEventHandler('EVENT_ROBBERY_LOCATION_STATE_CHANGED', function(data) end)
```

## Data

- `robberyLocation` (integer): Robbery location identifier.
- `state` (integer): State reached.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
