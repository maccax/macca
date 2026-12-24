---
name: SetVehicleDoorBroken
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleDoorBroken

Breaks an intact door. True removes the part. False allows it to fall off if the vehicle supports it.

```lua
SetVehicleDoorBroken(vehicle: Vehicle, doorIndex: integer, removeDoor: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle.
- `removeDoor` (boolean): true: the door disappears; false: it comes off.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the door of the driver falls off
SetVehicleDoorBroken(GetVehiclePedIsUsing(PlayerPedId()), 0, false)
```
