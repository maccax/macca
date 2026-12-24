---
name: SetVehicleDoorControl
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleDoorControl

Sets the door opening from 0 to 1. A zero skipReset first tries to restore a broken door. Any other value skips this step.

```lua
SetVehicleDoorControl(vehicle: Vehicle, doorIndex: integer, skipReset: integer, openRatio: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle.
- `skipReset` (integer): 0: puts a broken door back first; anything else: does not.
- `openRatio` (number): How far it opens, from 0 to 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the boot, half open
SetVehicleDoorControl(GetVehiclePedIsUsing(PlayerPedId()), 5, 1, 0.5)
```
