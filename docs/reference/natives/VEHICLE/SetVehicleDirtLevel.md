---
name: SetVehicleDirtLevel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleDirtLevel

Sets the amount of dirt on the vehicle.

```lua
SetVehicleDirtLevel(vehicle: Vehicle, dirtLevel: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `dirtLevel` (number): Dirt fraction, 0.0 clean through 1.0 dirty. Values are clamped.

## Returns

No return value.

## Notes

Client only. Use the 0 to 1 scale. ResetAllVehicleDirt removes accumulated dirt.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then SetVehicleDirtLevel(car, 0.25) end
```

See also: ResetAllVehicleDirt, SetVehicleFixed
