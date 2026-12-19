---
name: EVENT_SCRIPT_GUNSHOT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SCRIPT_GUNSHOT

A character fires a gun.

```lua
AddEventHandler('EVENT_SCRIPT_GUNSHOT', function(data) end)
```

## Data

- `shooter` (entity handle): Character firing the shot.
- `shotTarget` (entity handle): Entity linked to the shot, if reported.
- `weaponHash` (hash): Weapon identifier.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
