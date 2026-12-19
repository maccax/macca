---
name: Entity
kind: function
category: ENTITY
status: stable
confidence: verified
---

# Entity

Values attached to an entity, that everyone can read.

```lua
Entity(entity: Entity): {state: table}
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object.

## Returns

The entity, with its state.

## Notes

Client and server. A shared entity has the same state for everyone who sees it; a player far away reads nil. One that only exists in your game (NetworkGetNetworkIdFromEntity gives 0) keeps its state in your game. On the server, writing reaches every player. On the client, state.key = value stays in your own game; state:set(key, value, true) reaches everyone, only for yourself and for the entities you simulate. The server can refuse every client write: set scripting_clientStateWrites 0. The state disappears a few seconds after the entity.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
Entity(car).state:set('fuel', 40, true)
print(Entity(car).state.fuel)
```

See also: Player, NetworkGetNetworkIdFromEntity, AddStateBagChangeHandler
