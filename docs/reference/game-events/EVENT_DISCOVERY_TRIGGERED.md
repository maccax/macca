---
name: EVENT_DISCOVERY_TRIGGERED
kind: game-event
status: stable
confidence: strong
---

# EVENT_DISCOVERY_TRIGGERED

The game registers a discovery.

```lua
AddEventHandler('EVENT_DISCOVERY_TRIGGERED', function(data) end)
```

## Data

- `discoveryId` (integer): Discovery identifier.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
