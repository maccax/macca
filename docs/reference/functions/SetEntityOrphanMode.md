---
name: SetEntityOrphanMode
kind: function
category: ENTITY
status: stable
confidence: verified
---

# SetEntityOrphanMode

Chooses what becomes of an entity created by a player's script when no one is left to simulate it.

```lua
SetEntityOrphanMode(entity: Entity, mode: integer): boolean
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object.
- `mode` (integer): 0 (the default): it stays as long as its creator is connected or someone sees it. 1: it leaves with its creator. 2: it always stays.

## Returns

false when it is not an entity created by a player's script.

## Notes

Server only. As long as another player sees it, that player takes it over and nothing changes. An occupied vehicle waits for its last exit.

## Example

```lua
AddEventHandler('entityCreating', function(entity)
    if GetEntityScript(entity) == 'dog' then SetEntityOrphanMode(entity, 1) end
end)
```

See also: GetEntityOrphanMode, NetworkGetFirstEntityOwner
