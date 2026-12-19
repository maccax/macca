---
name: EVENT_PED_TRANSPORT_TRANSITION_STARTED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PED_TRANSPORT_TRANSITION_STARTED

Reports that a ped starts a transport transition involving a transport.

```lua
AddEventHandler('EVENT_PED_TRANSPORT_TRANSITION_STARTED', function(data) end)
```

## Data

- `transport` (entity handle): The vehicle.
- `ped` (entity handle): The character.
- `seatIndex` (integer): The seat: -1 the driver, 0 the front passenger, then the back seats.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
