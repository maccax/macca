---
name: DetachVehicleFromTrailer
kind: native
category: VEHICLE
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
DetachVehicleFromTrailer(GetVehiclePedIsUsing(PlayerPedId()))
```
