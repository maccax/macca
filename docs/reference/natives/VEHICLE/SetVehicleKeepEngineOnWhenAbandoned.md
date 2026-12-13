---
name: SetVehicleKeepEngineOnWhenAbandoned
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetVehicleKeepEngineOnWhenAbandoned

Controls whether the engine stays on when the vehicle is abandoned.

```lua
SetVehicleKeepEngineOnWhenAbandoned(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
