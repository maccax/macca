---
name: EVENT_PICKUP_SPAWNED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PICKUP_SPAWNED

A pickup appears in the world.

```lua
AddEventHandler('EVENT_PICKUP_SPAWNED', function(data) end)
```

## Data

- `pickup` (entity handle): Pickup object.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
