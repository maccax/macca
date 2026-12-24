---
name: SetVehicleDoorLatched
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleDoorLatched

If close is true, closes the door with closeOption and ignores latchFlag. Otherwise, sets the latch with latchFlag and ignores closeOption. Broken doors are skipped.

```lua
SetVehicleDoorLatched(vehicle: Vehicle, doorIndex: integer, close: boolean, latchFlag: boolean, closeOption: boolean = false): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle.
- `close` (boolean): Requests closure. Accepts true or false.
- `latchFlag` (boolean): The state of the latch, when close is false.
- `closeOption` (boolean): Passed on to the closing.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the boot closes
SetVehicleDoorLatched(GetVehiclePedIsUsing(PlayerPedId()), 5, true, false)
```
