---
name: IsVehicleStopped
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleStopped

Checks whether the vehicle is stopped.

```lua
IsVehicleStopped(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

true if the vehicle is stopped, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleStopped(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: SetVehicleHandbrake, IsVehicleBroughtToHalt
