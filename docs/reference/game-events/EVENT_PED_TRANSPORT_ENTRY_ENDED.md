---
name: EVENT_PED_TRANSPORT_ENTRY_ENDED
kind: game-event
status: stable
confidence: strong
---

# EVENT_PED_TRANSPORT_ENTRY_ENDED

The move to get into a vehicle has ended, whether or not the character is in it.

```lua
AddEventHandler('EVENT_PED_TRANSPORT_ENTRY_ENDED', function(data) end)
```

## Data

- `ped` (entity handle): The character.
- `transport` (entity handle): The vehicle.
- `seatIndex` (integer): The seat: -1 the driver, 0 the front passenger, then the back seats.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
