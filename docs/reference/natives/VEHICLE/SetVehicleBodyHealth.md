---
name: SetVehicleBodyHealth
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleBodyHealth

Sets bodywork condition as a fraction of full health.

```lua
SetVehicleBodyHealth(vehicle: Vehicle, bodyHealth: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose body condition should change.
- `bodyHealth` (number): Relative body health. Use 1 to request an undamaged body. The reading can differ from the requested value.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleBodyHealth(vehicle, 1.0) end
```

See also: SetVehicleFixed, SetVehicleEngineHealth
