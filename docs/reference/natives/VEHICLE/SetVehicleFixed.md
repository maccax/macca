---
name: SetVehicleFixed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleFixed

Repairs the vehicle's engine and bodywork.

```lua
SetVehicleFixed(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleFixed(vehicle) end
```

See also: GetVehicleEngineHealth, SetVehicleBodyHealth, SetVehicleCanBeVisiblyDamaged, SetVehicleIsConsideredByPlayer
