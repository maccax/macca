---
name: EVENT_VEHICLE_MOD_REMOVED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_VEHICLE_MOD_REMOVED

A part was removed from a vehicle by the game. Not sent when a script calls RemoveVehicleMod (checked in game).

```lua
AddEventHandler('EVENT_VEHICLE_MOD_REMOVED', function(data) end)
```

## Data

- `vehicle` (entity handle): Vehicle whose parts changed.
- `mod` (hash): Key of the part.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
