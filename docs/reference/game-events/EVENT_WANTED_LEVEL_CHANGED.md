---
name: EVENT_WANTED_LEVEL_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_WANTED_LEVEL_CHANGED

Reports a change in the ped's wanted level.

```lua
AddEventHandler('EVENT_WANTED_LEVEL_CHANGED', function(data) end)
```

## Data

- `ped` (entity handle): Ped associated with the change.
- `previousLevel` (integer): First wanted level supplied to the transition.
- `newLevel` (integer): Updated wanted level. A listener tests for 0 and 6.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
