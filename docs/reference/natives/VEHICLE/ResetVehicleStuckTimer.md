---
name: ResetVehicleStuckTimer
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ResetVehicleStuckTimer

Resets the selected vehicle stuck timer.

```lua
ResetVehicleStuckTimer(vehicle: Vehicle, timerIndex: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `timerIndex` (integer): Selector for the vehicle's stuck timer. Observed values include 4.

## Returns

No return value.

## Notes

Client only. Index 4 is used when resetting. The meaning of each timer index is unconfirmed. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetVehicleStuckTimer(GetVehiclePedIsUsing(PlayerPedId()), 4)
```
