---
name: EVENT_PROJECTILE_WHIZZED_BY
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PROJECTILE_WHIZZED_BY

Event classified as projectile whizzed by.

```lua
AddEventHandler('EVENT_PROJECTILE_WHIZZED_BY', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
