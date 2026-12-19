---
name: EVENT_VEHICLE_DAMAGE_WEAPON
kind: game-event
status: experimental
confidence: strong
---

# EVENT_VEHICLE_DAMAGE_WEAPON

Event classified as vehicle damage weapon.

```lua
AddEventHandler('EVENT_VEHICLE_DAMAGE_WEAPON', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
