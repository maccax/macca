---
name: EVENT_PERSCHAR_PED_SPAWNED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PERSCHAR_PED_SPAWNED

A persistent character spawns in the world.

```lua
AddEventHandler('EVENT_PERSCHAR_PED_SPAWNED', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `persistentCharacter` (integer): Persistent character identifier.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
