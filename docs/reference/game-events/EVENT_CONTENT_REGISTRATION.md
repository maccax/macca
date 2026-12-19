---
name: EVENT_CONTENT_REGISTRATION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CONTENT_REGISTRATION

The game reports content registration for a character.

```lua
AddEventHandler('EVENT_CONTENT_REGISTRATION', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `contentId` (integer): Identifier of the registered content.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
