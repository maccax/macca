---
name: EVENT_SHOPKEEPER_STATUS_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOPKEEPER_STATUS_CHANGED

A shopkeeper's status changes.

```lua
AddEventHandler('EVENT_SHOPKEEPER_STATUS_CHANGED', function(data) end)
```

## Data

- `shopkeeper` (entity handle): Shopkeeper involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
