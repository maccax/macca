---
name: EVENT_PED_NOT_ENTERED_TRANSPORT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PED_NOT_ENTERED_TRANSPORT

An attempt to enter a vehicle does not complete.

```lua
AddEventHandler('EVENT_PED_NOT_ENTERED_TRANSPORT', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `transport` (entity handle): Vehicle involved in the attempt.
- `seatIndex` (integer): Target seat index, minus one for the driver.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
