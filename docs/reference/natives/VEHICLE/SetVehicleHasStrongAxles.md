---
name: SetVehicleHasStrongAxles
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleHasStrongAxles

Enables or disables strengthened axles on the vehicle.

```lua
SetVehicleHasStrongAxles(vehicle: Vehicle, strongAxles: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `strongAxles` (boolean): true selects reinforced axles.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleHasStrongAxles(vehicle, true) end
```

See also: SetVehicleHasUnbreakableLights, SetVehicleEngineCanDegrade
