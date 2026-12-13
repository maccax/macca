---
name: SetVehicleFullbeam
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# SetVehicleFullbeam

Toggles the vehicle’s presumed high-beam setting.

```lua
SetVehicleFullbeam(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only. The effect on high-beam range awaits confirmation.

See also: SetVehicleHasUnbreakableLights, SetVehicleLights
