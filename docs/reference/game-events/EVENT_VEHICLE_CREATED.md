---
name: EVENT_VEHICLE_CREATED
kind: game-event
status: stable
confidence: verified
---

# EVENT_VEHICLE_CREATED

Reports vehicle creation in the local world.

```lua
AddEventHandler('EVENT_VEHICLE_CREATED', function(data) end)
```

## Data

- `vehicle` (entity handle): The entity. It may already be gone.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
