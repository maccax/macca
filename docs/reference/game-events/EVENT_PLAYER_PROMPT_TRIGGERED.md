---
name: EVENT_PLAYER_PROMPT_TRIGGERED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PLAYER_PROMPT_TRIGGERED

The player activates an action prompt.

```lua
AddEventHandler('EVENT_PLAYER_PROMPT_TRIGGERED', function(data) end)
```

## Data

- `promptHash` (hash): Prompt identifier.
- `promptEntity` (entity handle): Entity linked to the prompt.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
