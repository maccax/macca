---
name: EVENT_LOCATION_DISCOVERED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_LOCATION_DISCOVERED

A location is discovered.

```lua
AddEventHandler('EVENT_LOCATION_DISCOVERED', function(data) end)
```

## Data

- `discoveryId` (integer): Discovery identifier.
- `position` (vector3): Event position in the world.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
