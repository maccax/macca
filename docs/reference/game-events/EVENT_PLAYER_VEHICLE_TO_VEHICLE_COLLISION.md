---
name: EVENT_PLAYER_VEHICLE_TO_VEHICLE_COLLISION
kind: game-event
status: stable
confidence: strong
---

# EVENT_PLAYER_VEHICLE_TO_VEHICLE_COLLISION

The vehicle of a player and another one have hit each other.

```lua
AddEventHandler('EVENT_PLAYER_VEHICLE_TO_VEHICLE_COLLISION', function(data) end)
```

## Data

- `vehicle` (entity handle): One of the two vehicles.
- `otherVehicle` (entity handle): The other one.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
