---
name: GetVehicleExteriorDirtLevel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleExteriorDirtLevel

Returns the vehicle's exterior dirt level. The setting ranges from 0 to 1.

```lua
GetVehicleExteriorDirtLevel(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Returns the vehicle's exterior dirt level. The setting ranges from 0 to 1.

## Notes

Client only. Checked in game on 21/12/2026: 0.9 after SetVehicleDirtLevel(vehicle, 0.9).

## Example

```lua
print(GetVehicleExteriorDirtLevel(GetVehiclePedIsUsing(PlayerPedId())))
```
