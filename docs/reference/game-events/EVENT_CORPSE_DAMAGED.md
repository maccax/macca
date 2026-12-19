---
name: EVENT_CORPSE_DAMAGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CORPSE_DAMAGED

A dead body takes damage.

```lua
AddEventHandler('EVENT_CORPSE_DAMAGED', function(data) end)
```

## Data

- `source` (entity handle): Entity that caused the event.
- `corpse` (entity handle): Body taking damage.
- `cause` (hash): Damage cause code.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
