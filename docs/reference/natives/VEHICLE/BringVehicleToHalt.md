---
name: BringVehicleToHalt
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# BringVehicleToHalt

Requests a controlled stop of the vehicle.

```lua
BringVehicleToHalt(vehicle: Vehicle, distance: number, durationMs: integer, controlVertical: boolean, haltOption: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `distance` (number): Distance requested by the operation, in world distance units.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.
- `controlVertical` (boolean): Requests control of vertical velocity. Accepts true or false.
- `haltOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
