---
name: NetworkGetEntityIsNetworked
kind: function
category: NETWORK
status: stable
confidence: strong
---

# NetworkGetEntityIsNetworked

Tells whether an entity is shared with the other players.

```lua
NetworkGetEntityIsNetworked(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): The entity.

## Returns

true when the other players can see it.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(NetworkGetEntityIsNetworked(vehicle))
```

See also: NetworkGetNetworkIdFromEntity
