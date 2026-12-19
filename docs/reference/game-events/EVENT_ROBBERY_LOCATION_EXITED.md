---
name: EVENT_ROBBERY_LOCATION_EXITED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ROBBERY_LOCATION_EXITED

A character leaves a robbery location.

```lua
AddEventHandler('EVENT_ROBBERY_LOCATION_EXITED', function(data) end)
```

## Data

- `robberyLocation` (integer): Robbery location identifier.
- `ped` (entity handle): Character involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
