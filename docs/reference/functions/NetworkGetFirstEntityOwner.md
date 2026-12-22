---
name: NetworkGetFirstEntityOwner
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkGetFirstEntityOwner

Gives the player whose script created an entity, whoever simulates it now.

```lua
NetworkGetFirstEntityOwner(entity: Entity): integer
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object.

## Returns

The server ID of the player, or -1.

## Notes

Server only. For an entity that no script created, the player who simulates it.

## Example

```lua
AddEventHandler('entityCreating', function(entity)
    print(GetPlayerName(NetworkGetFirstEntityOwner(entity)), 'creates', GetEntityScript(entity))
end)
```

See also: NetworkGetEntityOwner, GetEntityScript
