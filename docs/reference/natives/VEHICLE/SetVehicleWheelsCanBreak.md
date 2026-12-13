---
name: SetVehicleWheelsCanBreak
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleWheelsCanBreak

Controls whether the vehicle’s wheels can break.

```lua
SetVehicleWheelsCanBreak(vehicle: Vehicle, canBreak: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `canBreak` (boolean): true allows breakage, false prevents it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleWheelsCanBreak(vehicle, true) end
```

See also: SetVehicleIsConsideredByPlayer, SetVehicleHasUnbreakableLights
