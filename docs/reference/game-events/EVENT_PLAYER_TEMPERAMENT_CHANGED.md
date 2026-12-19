---
name: EVENT_PLAYER_TEMPERAMENT_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PLAYER_TEMPERAMENT_CHANGED

The player character's temperament changes.

```lua
AddEventHandler('EVENT_PLAYER_TEMPERAMENT_CHANGED', function(data) end)
```

## Data

- `characterHash` (hash): Character record identifier.
- `temperChange` (number): Signed change in temperament.
- `changeFlags` (integer): Flags describing the change.
- `flags` (integer): Combined flags to read one bit at a time.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
