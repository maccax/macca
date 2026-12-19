---
name: EVENT_PED_TRANSPORT_TRANSITION_FAILED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PED_TRANSPORT_TRANSITION_FAILED

A character did not manage to get into or out of a vehicle.

```lua
AddEventHandler('EVENT_PED_TRANSPORT_TRANSITION_FAILED', function(data) end)
```

## Data

- `ped` (entity handle): The character.
- `transport` (entity handle): The vehicle.
- `seatIndex` (integer): The seat: -1 the driver, 0 the front passenger, then the back seats.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
