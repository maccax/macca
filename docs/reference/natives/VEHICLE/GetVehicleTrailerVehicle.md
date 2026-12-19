---
name: GetVehicleTrailerVehicle
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleTrailerVehicle

Writes the trailer attached to the towing vehicle and reports whether it was found.

```lua
GetVehicleTrailerVehicle(vehicle: Vehicle): (boolean, Entity)
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

- `found` (boolean): True if the vehicle has a trailer.
- `trailerOut` (Entity): Trailer attached to the vehicle.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, trailerOut = GetVehicleTrailerVehicle(GetVehiclePedIsUsing(PlayerPedId()))
print(found, trailerOut)
```
