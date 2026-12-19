---
name: EVENT_FISHING_FLAGS_CHANGED
kind: game-event
status: experimental
confidence: verified
---

# EVENT_FISHING_FLAGS_CHANGED

The character's fishing flags change.

```lua
AddEventHandler('EVENT_FISHING_FLAGS_CHANGED', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `addedFlags` (integer): Bits that just switched on.
- `removedFlags` (integer): Bits that just switched off.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
