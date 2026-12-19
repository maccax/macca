---
name: EVENT_PICKUP_LIGHT_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PICKUP_LIGHT_CHANGED

The light associated with a pickup changes.

```lua
AddEventHandler('EVENT_PICKUP_LIGHT_CHANGED', function(data) end)
```

## Data

- `pickup` (entity handle): Pickup object.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
