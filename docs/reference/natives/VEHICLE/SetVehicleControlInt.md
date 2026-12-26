---
name: SetVehicleControlInt
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetVehicleControlInt

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sends an integer to a vehicle control.

```lua
SetVehicleControlInt(vehicle: Vehicle, controlId: int64, value: integer, flags: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `controlId` (int64): Unmodified 64-bit control ID.
- `value` (integer): Value to send to the control.
- `flags` (integer): Control options, zero observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- controlId: unmodified 64-bit control ID
-- value: value to send to the control
-- flags: control options, zero observed
SetVehicleControlInt(GetVehiclePedIsUsing(PlayerPedId()), controlId, value, flags)
```
