---
name: NetworkRegisterEntityAsNetworked
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkRegisterEntityAsNetworked

Shows every player an entity that existed only in this game.

```lua
NetworkRegisterEntityAsNetworked(entity: Entity): void
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object your script created for this player only.

## Notes

Client only. Same rules as CreatePed with isNetwork: the server gives it a network ID a moment later, or refuses it, and it then stays in this game only.

## Example

```lua
NetworkRegisterEntityAsNetworked(ped)
while not NetworkGetEntityIsNetworked(ped) do Wait(50) end
```

See also: NetworkGetEntityIsNetworked, CreatePed, CreateVehicle (layer)
