---
name: SetVehicleCanBeVisiblyDamaged
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleCanBeVisiblyDamaged

Controls whether damage can appear on the vehicle.

```lua
SetVehicleCanBeVisiblyDamaged(vehicle: Vehicle, canBeDamaged: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `canBeDamaged` (boolean): true permits visible vehicle damage, false suppresses its visual effect.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleCanBeVisiblyDamaged(vehicle, true) end
```

See also: SetVehicleCanBreak, SetVehicleFixed
