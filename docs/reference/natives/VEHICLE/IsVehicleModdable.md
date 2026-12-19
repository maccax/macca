---
name: IsVehicleModdable
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsVehicleModdable

Tells whether a vehicle can take parts.

```lua
IsVehicleModdable(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Number of the vehicle.

## Returns

true when the vehicle can take parts, otherwise false.

## Notes

Client only. Called in a workshop on 18/12/2026 without error. It does not tell whether a part has finished being fitted. Our name: the real one is not known.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if IsVehicleModdable(car) then print(GetVehicleModKit(car)) end
```

See also: GetVehicleModKit, SetVehicleMod
