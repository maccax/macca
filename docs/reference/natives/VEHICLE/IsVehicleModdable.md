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

- `vehicle` (Vehicle): Existing vehicle to check. A missing reference returns false.

## Returns

true when the vehicle takes parts; false when it does not or does not exist. Check the part you want separately.

## Notes

Client only. Called in a workshop on 18/12/2026 without error. It does not tell whether a part has finished being fitted. Our name: the real one is not known.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if IsVehicleModdable(car) then print(GetVehicleModKit(car)) end
```

See also: GetVehicleModKit, SetVehicleMod
