---
name: EVENT_LAW_OPEN_FIRE_STATE_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_LAW_OPEN_FIRE_STATE_CHANGED

Law enforcement switches permission to open fire on or off.

```lua
AddEventHandler('EVENT_LAW_OPEN_FIRE_STATE_CHANGED', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.
- `openFire` (boolean): Whether law enforcement may open fire.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
