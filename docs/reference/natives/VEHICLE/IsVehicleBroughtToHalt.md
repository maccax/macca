---
name: IsVehicleBroughtToHalt
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsVehicleBroughtToHalt

Checks whether the vehicle has reached a halt under a halt request.

```lua
IsVehicleBroughtToHalt(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

true if the vehicle has reached a halt under a halt request, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleBroughtToHalt(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: IsVehicleStopped, SetVehicleHandbrake
