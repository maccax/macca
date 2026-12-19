---
name: EVENT_VEHICLE_MOD_ADDED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_VEHICLE_MOD_ADDED

A part was installed on a vehicle by the game. Not sent when a script calls SetVehicleMod (checked in game).

```lua
AddEventHandler('EVENT_VEHICLE_MOD_ADDED', function(data) end)
```

## Data

- `vehicle` (entity handle): Vehicle whose parts changed.
- `mod` (hash): Key of the part.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
