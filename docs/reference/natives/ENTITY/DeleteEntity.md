---
name: DeleteEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# DeleteEntity

Removes an entity created by a resource: a character, a vehicle or an object, each by the game's own path. Never the player's character.

```lua
DeleteEntity(entity: Entity): void
```

## Parameters

- `entity` (Entity): The entity to remove. The layer passes it by reference, as the game expects.

## Returns

On the client: nothing. On the server: true when it was removed, false for a passer-by of the population or a number it does not know.

## Notes

Client and server. DELETE_ENTITY of the game, which takes the entity by reference (Entity* in the previous game); the layer keeps the variable for the call. A vehicle of the player's network is given back to the server. Tried on 18/12/2026: a car and a character created by a resource are removed. On a client, a vehicle goes for everyone when this player drives it, was the last to drive it, or when one of their scripts created it and nobody drives it; any other one comes back after a second. On the server: removes for everyone a vehicle, whoever created it, an object of the server, or what a script created (a character too), and returns true; false for a passer-by of the population, or a number it does not know. One that a player drives is removed from their game too; one with a passenger goes when the last of them gets out. On the server, an object of the server is removed for everyone at once.

## Example

```lua
-- a car for ten seconds
CreateThread(function()
    local car = CreateVehicle('akane', GetOffsetFromEntityInWorldCoords(PlayerPedId(), vector3(0.0, 5.0, 0.5)), 0.0)
    Wait(10000)
    DeleteEntity(car)
end)
```

See also: SetEntityAsMissionEntity
