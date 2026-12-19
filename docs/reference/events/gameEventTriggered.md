---
name: gameEventTriggered
kind: event
side: client
cancellable: no
---

# gameEventTriggered

Something has happened in the player's game: a character took damage, got into a vehicle, the screen faded... name is the name of the game event, data what it holds, by field name. Every event of the game that has a known name comes through here.

```lua
AddEventHandler('gameEventTriggered', function(name, data) end)
```

## Arguments

- `name` (string)
- `data` (table)

## Example

```lua
AddEventHandler('gameEventTriggered', function(name, data)
    if name == 'EVENT_ENTITY_DAMAGED' then
        print(data.victim, data.source, data.damage)
    end
end)

-- Only one of them: cheaper, the others are not read at all.
AddEventHandler('EVENT_PED_ENTERED_TRANSPORT', function(data)
    if data.ped == PlayerPedId() then print('seat', data.seatIndex) end
end)
```

## Notes

Prefer a handler named after the event: the game's other events are then not read. An entity field is 0 when there is no entity, and the entity may already be gone. Two similar events close together may arrive as one. The events and their fields: game-events/.
