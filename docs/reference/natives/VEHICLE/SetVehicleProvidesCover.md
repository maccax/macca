---
name: SetVehicleProvidesCover
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetVehicleProvidesCover

Controls use of the vehicle as cover.

```lua
SetVehicleProvidesCover(vehicle: Vehicle, enabled: boolean, coverOption: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.
- `coverOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
