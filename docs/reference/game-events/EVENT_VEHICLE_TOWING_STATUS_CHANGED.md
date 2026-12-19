---
name: EVENT_VEHICLE_TOWING_STATUS_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_VEHICLE_TOWING_STATUS_CHANGED

A vehicle's towing status changes.

```lua
AddEventHandler('EVENT_VEHICLE_TOWING_STATUS_CHANGED', function(data) end)
```

## Data

- `towingStatus` (integer): Towing state.
- `vehicle` (entity handle): Vehicle involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
