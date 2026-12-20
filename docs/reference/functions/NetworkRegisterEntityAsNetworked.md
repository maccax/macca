---
name: NetworkRegisterEntityAsNetworked
kind: function
category: NETWORK
status: stable
confidence: strong
---

# NetworkRegisterEntityAsNetworked

Does nothing: Macca already shares the entities. Kept for the scripts that call it.

```lua
NetworkRegisterEntityAsNetworked(entity: Entity): void
```

## Parameters

- `entity` (Entity): The entity.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
NetworkRegisterEntityAsNetworked(vehicle)
```

See also: NetworkGetNetworkIdFromEntity
