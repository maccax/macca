---
name: SetVehicleControlFloat
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetVehicleControlFloat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sends a floating point value to a vehicle control.

```lua
SetVehicleControlFloat(vehicle: Vehicle, controlId: int64, value: number, flags: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `controlId` (int64): Unmodified 64-bit control ID.
- `value` (number): Value to send to the control.
- `flags` (integer): Control options, zero observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- controlId: unmodified 64-bit control ID
-- flags: control options, zero observed
SetVehicleControlFloat(GetVehiclePedIsUsing(PlayerPedId()), controlId, 1.0, flags)
```
