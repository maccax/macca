---
name: SetVehicleHasUnbreakableLights
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleHasUnbreakableLights

Controls whether the vehicle's lights are unbreakable.

```lua
SetVehicleHasUnbreakableLights(vehicle: Vehicle, unbreakable: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `unbreakable` (boolean): true makes vehicle lights unbreakable.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleHasUnbreakableLights(vehicle, true) end
```

See also: SetVehicleLights, SetVehicleFullbeam, SetVehicleWheelsCanBreak, SetVehicleHasStrongAxles
