---
name: EVENT_SHOCKING_WEAPON_HOLSTERED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOCKING_WEAPON_HOLSTERED

Identifies a reaction stimulus involving a weapon being holstered.

```lua
AddEventHandler('EVENT_SHOCKING_WEAPON_HOLSTERED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
