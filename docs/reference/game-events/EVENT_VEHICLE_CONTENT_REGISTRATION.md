---
name: EVENT_VEHICLE_CONTENT_REGISTRATION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_VEHICLE_CONTENT_REGISTRATION

Content registration is reported for a vehicle.

```lua
AddEventHandler('EVENT_VEHICLE_CONTENT_REGISTRATION', function(data) end)
```

## Data

- `vehicle` (entity handle): Vehicle involved.
- `contentId` (integer): Identifier of the registered content.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
