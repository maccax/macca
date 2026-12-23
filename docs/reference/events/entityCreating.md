---
name: entityCreating
kind: event
side: server
cancellable: yes
---

# entityCreating

The script of a player is about to show a new ped, vehicle or object to everyone. No one sees it yet. Call CancelEvent() to refuse it: it is removed from that player's game too. The entity functions of the server already work on it: NetworkGetFirstEntityOwner, GetEntityScript, GetEntityModel, GetEntityCoords, SetEntityOrphanMode.

```lua
AddEventHandler('entityCreating', function(entity) end)
```

## Arguments

- `entity` (Entity)

## Example

```lua
-- Only the zombies resource may create shared peds.
AddEventHandler('entityCreating', function(entity)
    if GetEntityScript(entity) ~= 'zombies' then CancelEvent() end
end)
```

## Notes

Only for what the scripts of the players create with isNetwork: the traffic, the players' cars and what they hold never come here. Nothing is read while no resource listens.
