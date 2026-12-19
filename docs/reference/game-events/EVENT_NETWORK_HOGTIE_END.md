---
name: EVENT_NETWORK_HOGTIE_END
kind: game-event
status: experimental
confidence: strong
---

# EVENT_NETWORK_HOGTIE_END

Event classified as network hogtie end.

```lua
AddEventHandler('EVENT_NETWORK_HOGTIE_END', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
