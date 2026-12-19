---
name: EVENT_PLAYER_PED_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PLAYER_PED_CHANGED

The player takes control of another character.

```lua
AddEventHandler('EVENT_PLAYER_PED_CHANGED', function(data) end)
```

## Data

- `newPed` (entity handle): Character now under control.
- `previousPed` (entity handle): Previous character if still available.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
