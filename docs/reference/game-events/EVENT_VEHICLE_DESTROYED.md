---
name: EVENT_VEHICLE_DESTROYED
kind: game-event
status: stable
confidence: verified
---

# EVENT_VEHICLE_DESTROYED

Reports vehicle removal in the local world.

```lua
AddEventHandler('EVENT_VEHICLE_DESTROYED', function(data) end)
```

## Data

- `vehicle` (entity handle): The entity. It may already be gone.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
