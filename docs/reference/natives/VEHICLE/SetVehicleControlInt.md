---
name: SetVehicleControlInt
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleControlInt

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleControlInt(GetVehiclePedIsUsing(PlayerPedId()), 0, 0, 0)
```
