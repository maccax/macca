---
name: EVENT_ROBBERY_ELEMENT_INTERACTION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ROBBERY_ELEMENT_INTERACTION

A character interacts with an object at a robbery location.

```lua
AddEventHandler('EVENT_ROBBERY_ELEMENT_INTERACTION', function(data) end)
```

## Data

- `robberyLocation` (integer): Robbery location identifier.
- `robberyObject` (entity handle): Object used by the character at the robbery location.
- `ped` (entity handle): Character involved.
- `interactionHash` (hash): Interaction identifier.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
