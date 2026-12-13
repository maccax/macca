---
name: SetVehicleCanBreak
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleCanBreak

Controls whether the vehicle can break.

```lua
SetVehicleCanBreak(vehicle: Vehicle, canBreak: boolean): void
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
if vehicle ~= 0 then SetVehicleCanBreak(vehicle, true) end
```

See also: SetVehicleEngineCanDegrade, SetVehicleCanBeVisiblyDamaged
