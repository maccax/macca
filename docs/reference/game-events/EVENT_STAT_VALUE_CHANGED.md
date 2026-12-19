---
name: EVENT_STAT_VALUE_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_STAT_VALUE_CHANGED

A stat value changes.

```lua
AddEventHandler('EVENT_STAT_VALUE_CHANGED', function(data) end)
```

## Data

- `statHash` (hash): Primary stat key.
- `categoryHash` (hash): Second key identifying the stat.
- `detailHash` (hash): Third key distinguishing stat variants.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
