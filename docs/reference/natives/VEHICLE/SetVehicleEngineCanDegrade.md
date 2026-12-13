---
name: SetVehicleEngineCanDegrade
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleEngineCanDegrade

Controls whether the engine can deteriorate.

```lua
SetVehicleEngineCanDegrade(vehicle: Vehicle, canDegrade: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `canDegrade` (boolean): true allows engine wear and degradation.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleEngineCanDegrade(vehicle, true) end
```

See also: GetIsVehicleEngineRunning, SetVehicleEngineOn, SetVehicleHasStrongAxles, SetVehicleCanBreak
