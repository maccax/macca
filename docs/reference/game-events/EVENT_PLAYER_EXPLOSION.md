---
name: EVENT_PLAYER_EXPLOSION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PLAYER_EXPLOSION

Reports an explosion associated with the local player. The identity of its author is unresolved.

```lua
AddEventHandler('EVENT_PLAYER_EXPLOSION', function(data) end)
```

## Data

- `explosionCode` (integer): Code from the explosion object.
- `center` (vector3): Explosion center in world coordinates.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
