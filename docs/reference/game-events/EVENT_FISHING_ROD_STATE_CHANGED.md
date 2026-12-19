---
name: EVENT_FISHING_ROD_STATE_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_FISHING_ROD_STATE_CHANGED

A character's fishing rod changes state.

```lua
AddEventHandler('EVENT_FISHING_ROD_STATE_CHANGED', function(data) end)
```

## Data

- `rod` (entity handle): Fishing rod involved.
- `ped` (entity handle): Character involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
