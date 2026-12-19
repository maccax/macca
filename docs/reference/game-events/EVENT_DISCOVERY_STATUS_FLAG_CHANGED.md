---
name: EVENT_DISCOVERY_STATUS_FLAG_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_DISCOVERY_STATUS_FLAG_CHANGED

A discovery flag is switched on or off.

```lua
AddEventHandler('EVENT_DISCOVERY_STATUS_FLAG_CHANGED', function(data) end)
```

## Data

- `discoveryId` (integer): Discovery identifier.
- `flagIndex` (integer): Index of the flag that changed.
- `enabled` (boolean): Whether the flag is now set.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
