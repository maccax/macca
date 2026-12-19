---
name: EVENT_ROBBERY_LOCATION_ACTIVATED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ROBBERY_LOCATION_ACTIVATED

A robbery location becomes active.

```lua
AddEventHandler('EVENT_ROBBERY_LOCATION_ACTIVATED', function(data) end)
```

## Data

- `robberyLocation` (integer): Robbery location identifier.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
