---
name: EVENT_PED_EXITING_TRANSPORT
kind: game-event
status: stable
confidence: strong
---

# EVENT_PED_EXITING_TRANSPORT

Reports that a ped starts leaving a transport.

```lua
AddEventHandler('EVENT_PED_EXITING_TRANSPORT', function(data) end)
```

## Data

- `transport` (entity handle): The vehicle.
- `ped` (entity handle): The character.
- `seatIndex` (integer): The seat: -1 the driver, 0 the front passenger, then the back seats.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
