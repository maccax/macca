---
name: EVENT_WANTED_DISABLED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_WANTED_DISABLED

The wanted system is disabled for a character.

```lua
AddEventHandler('EVENT_WANTED_DISABLED', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
