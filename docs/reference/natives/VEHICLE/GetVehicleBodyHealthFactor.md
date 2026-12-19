---
name: GetVehicleBodyHealthFactor
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleBodyHealthFactor

Returns a cached vehicle factor used in body-health calculations. A dirty cache is recomputed from weighted component values.

```lua
GetVehicleBodyHealthFactor(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.

## Returns

Returns a cached vehicle factor used in body-health calculations.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleBodyHealthFactor(GetVehiclePedIsUsing(PlayerPedId())))
```
