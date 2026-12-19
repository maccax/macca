---
name: EVENT_PLAYER_UNABLE_TO_ENTER_VEHICLE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PLAYER_UNABLE_TO_ENTER_VEHICLE

The player fails to enter a vehicle.

```lua
AddEventHandler('EVENT_PLAYER_UNABLE_TO_ENTER_VEHICLE', function(data) end)
```

## Data

- `playerPed` (entity handle): Player character.
- `vehicle` (entity handle): Vehicle involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
