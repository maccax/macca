---
name: EVENT_LEADER_HOLSTERED_WEAPON
kind: game-event
status: experimental
confidence: strong
---

# EVENT_LEADER_HOLSTERED_WEAPON

Event classified as leader holstered weapon.

```lua
AddEventHandler('EVENT_LEADER_HOLSTERED_WEAPON', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
