---
name: EVENT_SCRIPT_DOOR_INTERACTION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SCRIPT_DOOR_INTERACTION

An entity interacts with a door.

```lua
AddEventHandler('EVENT_SCRIPT_DOOR_INTERACTION', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.
- `door` (entity handle): Door being used.
- `actionType` (integer): Kind of action performed.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
