---
name: DeleteVehicle
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# DeleteVehicle

Requests vehicle removal and clears the supplied reference.

```lua
DeleteVehicle(vehicleRef: Vehicle): void
```

## Parameters

- `vehicleRef` (Vehicle): 16-byte vehicle reference. Deletion clears it.

## Returns

No return value.

## Notes

Client and server. Deletion clears both words of that reference. Checked in game on 19/12/2026: the car is gone. On the server: removes for everyone a vehicle, whoever created it, an object of the server, or what a script created (a character too), and returns true; false for a passer-by of the population, or a number it does not know. One that a player drives is removed from their game too; one with a passenger goes when the last of them gets out.

## Example

```lua
DeleteVehicle(GetVehiclePedIsUsing(PlayerPedId()))
```

See also: DeleteEntity
