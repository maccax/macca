---
name: DeleteVehicle
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# DeleteVehicle

Removes a vehicle from the world.

```lua
DeleteVehicle(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): The vehicle to remove.

## Returns

On the client: nothing. On the server: true when it was removed, false for a passer-by of the population or a number it does not know.

## Notes

Client and server. Seen in game on 19/12/2026. DeleteEntity does the same for a ped, a vehicle or an object. The number no longer works afterwards. On a client, a vehicle goes for everyone when this player drives it, was the last to drive it, or when one of their scripts created it and nobody drives it; any other one comes back after a second. On the server: removes for everyone a vehicle, whoever created it, an object of the server, or what a script created (a character too), and returns true; false for a passer-by of the population, or a number it does not know. One that a player drives is removed from their game too; one with a passenger goes when the last of them gets out.

## Example

```lua
local car = CreateVehicle('akane', GetEntityCoords(PlayerPedId()) + vector3(4.0, 0.0, 0.0), 0.0)
Wait(5000)
DeleteVehicle(car)
```

See also: DeleteEntity, DoesEntityExist
