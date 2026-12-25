---
name: HaveVehicleModsStreamedIn
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# HaveVehicleModsStreamedIn

Tells whether the parts asked for the vehicle are loaded and fitted.

```lua
HaveVehicleModsStreamedIn(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): The vehicle, just created or just dressed.

## Returns

Tells whether the parts asked for the vehicle are loaded and fitted.

## Notes

Client only. Checked in game on 25/12/2026: true at most 33 ms after the creation, or after fitting a paint, rims and a livery, on three models. To know whether the vehicle can be shown, wait for GetEntityAlpha to give 255 too.

## Example

```lua
SetVehicleMod(car, part)
while not HaveVehicleModsStreamedIn(car) do Wait(0) end
```

See also: GetEntityAlpha, IsVehicleHighDetail, SetVehicleMod
