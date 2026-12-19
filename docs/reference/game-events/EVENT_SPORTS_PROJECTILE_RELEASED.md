---
name: EVENT_SPORTS_PROJECTILE_RELEASED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SPORTS_PROJECTILE_RELEASED

A character releases a projectile during a sport.

```lua
AddEventHandler('EVENT_SPORTS_PROJECTILE_RELEASED', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `projectile` (entity handle): Object thrown during the activity.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
