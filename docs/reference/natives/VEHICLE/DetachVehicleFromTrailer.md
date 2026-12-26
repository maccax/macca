---
name: DetachVehicleFromTrailer
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# DetachVehicleFromTrailer

Requests release of the trailer attached to the vehicle.

```lua
DetachVehicleFromTrailer(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DetachVehicleFromTrailer(GetVehiclePedIsUsing(PlayerPedId()))
```
